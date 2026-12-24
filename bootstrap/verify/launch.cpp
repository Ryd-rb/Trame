// Trusted Windows verification harness. Only start executables selected by
// the campaign, in its quiescent private tree, after independent admission.
// No command interpreter, shell expansion, inherited search path or tools.
#define WIN32_LEAN_AND_MEAN
#define NOMINMAX
#define _WIN32_WINNT 0x0a00
#include <windows.h>
#include <bcrypt.h>
#include <psapi.h>
#include <algorithm>
#include <array>
#include <cstdint>
#include <cstdio>
#include <filesystem>
#include <iostream>
#include <limits>
#include <stdexcept>
#include <string>
#include <vector>
#pragma comment(lib, "bcrypt.lib")
#pragma comment(lib, "psapi.lib")
#pragma comment(lib, "user32.lib")

namespace fs = std::filesystem;
using W = std::wstring;
using Bytes = std::vector<unsigned char>;
using Args = std::vector<W>;

[[noreturn]] void fail(const char* operation, DWORD error = GetLastError()) {
    throw std::runtime_error(std::string(operation) + " (Windows " + std::to_string(error) + ")");
}
void require(bool ok, const char* message) {
    if (!ok) throw std::runtime_error(message);
}
struct Handle {
    HANDLE value;
    explicit Handle(HANDLE h = nullptr) : value(h) {}
    ~Handle() { reset(); }
    Handle(const Handle&) = delete;
    Handle& operator=(const Handle&) = delete;
    void reset(HANDLE h = nullptr) {
        if (value && value != INVALID_HANDLE_VALUE) CloseHandle(value);
        value = h;
    }
    HANDLE get() const {
        if (!value || value == INVALID_HANDLE_VALUE) fail("missing handle");
        return value;
    }
};

std::string utf8(const W& text) {
    if (text.empty()) return {};
    int n = WideCharToMultiByte(CP_UTF8, WC_ERR_INVALID_CHARS, text.data(),
                                static_cast<int>(text.size()), nullptr, 0, nullptr, nullptr);
    if (!n) fail("invalid Unicode");
    std::string out(n, '\0');
    if (!WideCharToMultiByte(CP_UTF8, WC_ERR_INVALID_CHARS, text.data(),
                             static_cast<int>(text.size()), out.data(), n, nullptr, nullptr))
        fail("Unicode conversion");
    return out;
}
std::string now() {
    SYSTEMTIME t{};
    GetSystemTime(&t);
    char out[48]{};
    std::snprintf(out, sizeof out, "%04u-%02u-%02uT%02u:%02u:%02u.%03uZ",
                  t.wYear,t.wMonth,t.wDay,t.wHour,t.wMinute,t.wSecond,t.wMilliseconds);
    return out;
}
Handle evidence;
void record(const std::string& line) {
    std::string row = now() + " " + line + "\n";
    DWORD bytes = 0;
    if (!WriteFile(evidence.get(),row.data(),static_cast<DWORD>(row.size()),&bytes,nullptr)
        || bytes != row.size()) fail("write verification log");
}
SECURITY_ATTRIBUTES inherit{sizeof(SECURITY_ATTRIBUTES),nullptr,TRUE};
HANDLE output(const fs::path& path, bool inheritable = true) {
    auto h = CreateFileW(path.c_str(), GENERIC_WRITE | GENERIC_READ, FILE_SHARE_READ,
                         inheritable ? &inherit : nullptr, CREATE_NEW, FILE_ATTRIBUTE_NORMAL,nullptr);
    if (h == INVALID_HANDLE_VALUE) fail("create new verification log");
    return h;
}
void ordinary(const fs::path& p, bool directory) {
    DWORD attributes = GetFileAttributesW(p.c_str());
    if (attributes == INVALID_FILE_ATTRIBUTES) fail("resolve campaign path");
    require(!(attributes & FILE_ATTRIBUTE_REPARSE_POINT)
        && ((attributes & FILE_ATTRIBUTE_DIRECTORY) != 0) == directory, "redirected or wrong path type");
}
void tree(fs::path p) {
    for (;;) {
        ordinary(p, true);
        if (p == p.root_path()) break;
        p = p.parent_path();
    }
}
W quote(const W& s) {
    require(s.find_first_of(L"\r\n") == W::npos, "line break in command argument");
    W result = L"\"";
    size_t slashes = 0;
    for (auto c : s) {
        if (c == L'\\') { ++slashes; continue; }
        result.append(c == L'"' ? 2 * slashes + 1 : slashes, L'\\');
        slashes = 0;
        result.push_back(c);
    }
    result.append(slashes * 2, L'\\');
    return result + L"\"";
}
struct Digest {
    BCRYPT_ALG_HANDLE alg{};
    BCRYPT_HASH_HANDLE state{};
    ~Digest() {
        if (state) BCryptDestroyHash(state);
        if (alg) BCryptCloseAlgorithmProvider(alg,0);
    }
    W file(HANDLE h) {
        if (BCryptOpenAlgorithmProvider(&alg,BCRYPT_SHA256_ALGORITHM,nullptr,0)
            || BCryptCreateHash(alg,&state,nullptr,0,nullptr,0,0)) fail("open SHA-256");
        Bytes buffer(1u << 20);
        for (;;) {
            DWORD n = 0;
            if (!ReadFile(h,buffer.data(),static_cast<DWORD>(buffer.size()),&n,nullptr))
                fail("read selected executable");
            if (!n) break;
            if (BCryptHashData(state,buffer.data(),n,0)) fail("hash executable");
        }
        unsigned char digest[32]{};
        if (BCryptFinishHash(state,digest,32,0)) fail("finish SHA-256");
        W out;
        for (auto v : digest) {
            out.push_back(L"0123456789abcdef"[v >> 4]);
            out.push_back(L"0123456789abcdef"[v & 15]);
        }
        return out;
    }
};
struct Attributes {
    Bytes storage;
    PPROC_THREAD_ATTRIBUTE_LIST list{};
    DWORD policy = PROCESS_CREATION_CHILD_PROCESS_RESTRICTED;
    ~Attributes() { if (list) DeleteProcThreadAttributeList(list); }
    void set(std::array<HANDLE,3>& handles, bool service) {
        const DWORD count = service ? 1u : 2u;
        SIZE_T size = 0;
        InitializeProcThreadAttributeList(nullptr,count,0,&size);
        require(size > 0,"missing process attribute support");
        storage.resize(size);
        auto p = reinterpret_cast<PPROC_THREAD_ATTRIBUTE_LIST>(storage.data());
        if (!InitializeProcThreadAttributeList(p,count,0,&size)) fail("attribute list");
        list = p;
        if (!UpdateProcThreadAttribute(list,0,PROC_THREAD_ATTRIBUTE_HANDLE_LIST,
            handles.data(),sizeof(HANDLE) * handles.size(),nullptr,nullptr)) fail("standard handles");
        if (!service && !UpdateProcThreadAttribute(list,0,PROC_THREAD_ATTRIBUTE_CHILD_PROCESS_POLICY,
            &policy,sizeof policy,nullptr,nullptr)) fail("child process policy");
    }
};
W environment(const fs::path& root, const fs::path& tmp, bool audit) {
    wchar_t system[MAX_PATH + 1]{};
    auto n = GetWindowsDirectoryW(system, MAX_PATH);
    if (!n || n >= MAX_PATH) fail("Windows root");
    W env;
    for (const auto& pair : Args{L"PATH="+(root / "empty").wstring(),
            L"SystemRoot="+W(system),L"TEMP="+tmp.wstring(),L"TMP="+tmp.wstring(),
            L"USERPROFILE="+tmp.wstring(),L"WINDIR="+W(system)}) {
        env += pair;
        env.push_back(0);
    }
    // Observe loader events with the same standard heap as an ordinary run.
    // Debugging a child otherwise enables heap-wide fill checks on allocation.
    if (audit) {
        env += L"_NO_DEBUG_HEAP=1";
        env.push_back(0);
    }
    env.push_back(0);
    return env;
}
enum class JobState { invalid, draining, complete };
constexpr JobState job_state(DWORD expected, DWORD total, DWORD active, DWORD killed) {
    if (!expected || expected != total || active > total || killed) return JobState::invalid;
    return active ? JobState::draining : JobState::complete;
}
static_assert(job_state(1,1,1,0) == JobState::draining);
static_assert(job_state(1,1,0,0) == JobState::complete);
static_assert(job_state(2,2,0,0) == JobState::complete);
static_assert(job_state(2,1,0,0) == JobState::invalid);
static_assert(job_state(1,2,0,0) == JobState::invalid);
static_assert(job_state(1,1,2,0) == JobState::invalid);
static_assert(job_state(1,1,0,1) == JobState::invalid);

struct Child {
    Handle exe, process, job, err;
    DWORD pid = 0;
    bool initial = false, exited = false;
    DWORD code = STILL_ACTIVE;
    size_t loads = 0;
    std::string label;
    ~Child() {
        if (process.value && WaitForSingleObject(process.value,0) != WAIT_OBJECT_0) {
            if (job.value) TerminateJobObject(job.value,125);
            TerminateProcess(process.value,125);
        }
    }
    void start(const fs::path& root, const fs::path& log, const Args& args,
               HANDLE in, HANDLE out, bool audit, const std::string& name, bool service = false) {
        label = name;
        require(args.size() >= 2 && args[0].size() == 64, "need executable pin and path");
        fs::path relative(args[1]);
        require(!relative.has_root_path() && relative.extension() == L".exe","relative executable required");
        for (const auto& component : relative)
            require(component != L"." && component != L".." && component.native().find(L':') == W::npos,
                    "invalid executable component");
        auto path = root / relative;
        tree(path.parent_path());
        ordinary(path,false);
        exe.reset(CreateFileW(path.c_str(),GENERIC_READ,FILE_SHARE_READ,nullptr,OPEN_EXISTING,
                              FILE_FLAG_OPEN_REPARSE_POINT,nullptr));
        BY_HANDLE_FILE_INFORMATION info{};
        if (!GetFileInformationByHandle(exe.get(),&info)) fail("executable binding");
        require(info.nNumberOfLinks == 1 && !(info.dwFileAttributes & FILE_ATTRIBUTE_REPARSE_POINT),
                "redirected executable");
        require(Digest().file(exe.get()) == args[0], "selected executable changed");
        W cmd = quote(path.wstring());
        for (size_t i = 2; i < args.size(); ++i) cmd += L" " + quote(args[i]);
        record(name+" pin="+utf8(args[0])+" command="+utf8(cmd));
        err.reset(output(log.wstring()+L".err"));
        auto tmp = root / "tmp" / log.filename();
        if (!CreateDirectoryW(tmp.c_str(),nullptr)) fail("create private temporary directory");
        auto env = environment(root,tmp,audit);
        job.reset(CreateJobObjectW(nullptr,nullptr));
        JOBOBJECT_EXTENDED_LIMIT_INFORMATION limits{};
        limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE | JOB_OBJECT_LIMIT_ACTIVE_PROCESS;
        limits.BasicLimitInformation.ActiveProcessLimit = service ? 2 : 1;
        if (!SetInformationJobObject(job.get(),JobObjectExtendedLimitInformation,&limits,sizeof limits))
            fail("set process limit");
        STARTUPINFOEXW si{};
        si.StartupInfo.cb = sizeof si;
        si.StartupInfo.dwFlags = STARTF_USESTDHANDLES | STARTF_USESHOWWINDOW;
        si.StartupInfo.wShowWindow = SW_HIDE;
        std::array<HANDLE,3> handles{in,out,err.get()};
        si.StartupInfo.hStdInput = in;
        si.StartupInfo.hStdOutput = out;
        si.StartupInfo.hStdError = err.get();
        Attributes attrs;
        attrs.set(handles,service);
        si.lpAttributeList = attrs.list;
        PROCESS_INFORMATION pi{};
        // Use the three explicit streams without asking Windows to start a
        // console host. The child-process restriction must hold during DLL init.
        DWORD flags = CREATE_UNICODE_ENVIRONMENT | CREATE_SUSPENDED | DETACHED_PROCESS | EXTENDED_STARTUPINFO_PRESENT;
        if (audit) flags |= service ? DEBUG_PROCESS : DEBUG_ONLY_THIS_PROCESS;
        if (!CreateProcessW(path.c_str(),cmd.data(),nullptr,nullptr,TRUE,flags,env.data(),
                            root.c_str(),&si.StartupInfo,&pi)) fail("start pinned executable");
        process.reset(pi.hProcess);
        Handle thread(pi.hThread);
        pid = pi.dwProcessId;
        if (!AssignProcessToJobObject(job.get(),process.get())) fail("assign process job");
        if (ResumeThread(thread.get()) == DWORD(-1)) fail("resume process");
        record(label+" pid="+std::to_string(pid));
    }
    void finish() {
        if (WaitForSingleObject(process.get(),30000) != WAIT_OBJECT_0) fail("join process");
        if (!GetExitCodeProcess(process.get(),&code)) fail("process status");
        // Release our last process handle before checking the job. The
        // fixture shares its parent's job and can finish in either order.
        process.reset();
        exited = true;
        if (!job.value) record(label+" exit="+std::to_string(code)+" loads="+std::to_string(loads));
    }
    void confirm_job(DWORD expected, ULONGLONG until) const {
        require(exited,"unjoined process");
        const auto start = GetTickCount64();
        for (;;) {
            JOBOBJECT_BASIC_ACCOUNTING_INFORMATION a{};
            if (!QueryInformationJobObject(job.get(),JobObjectBasicAccountingInformation,&a,sizeof a,nullptr))
                fail("query process accounting");
            auto state = job_state(expected,a.TotalProcesses,a.ActiveProcesses,a.TotalTerminatedProcesses);
            auto now = GetTickCount64();
            // The process exit event can precede the final accounting update.
            // Never retry an extra process, a missing process or a limit kill.
            if (state == JobState::draining && now < until && now-start < 1000) {
                Sleep(1);
                continue;
            }
            record(label+" exit="+std::to_string(code)+" processes="+std::to_string(a.TotalProcesses)
                +" loads="+std::to_string(loads)+" active="+std::to_string(a.ActiveProcesses)
                +" limit_exits="+std::to_string(a.TotalTerminatedProcesses)
                +" drain_ms="+std::to_string(now-start));
            require(state == JobState::complete,"job lineage mismatch");
            return;
        }
    }
};

// Record loader notifications for these direct children. Never inject,
// patch, read process data or attach to a pre-existing process.
void library(Child& child, const LOAD_DLL_DEBUG_INFO& info, bool device) {
    Handle h(info.hFile);
    W name(32768,0);
    DWORD len = h.value ? GetFinalPathNameByHandleW(h.value,name.data(),static_cast<DWORD>(name.size()),0) : 0;
    if (len && len < name.size()) {
        name.resize(len);
        if (!name.compare(0,4,L"\\\\?\\")) name.erase(0,4);
    } else {
        len = GetMappedFileNameW(child.process.get(),info.lpBaseOfDll,name.data(),static_cast<DWORD>(name.size()));
        if (!len || len >= name.size()) fail("library identity unavailable");
        name.resize(len);
        wchar_t drive[4096]{};
        wchar_t windows[MAX_PATH+1]{};
        auto n = GetWindowsDirectoryW(windows,MAX_PATH);
        if (!n || n >= MAX_PATH) fail("Windows path");
        W disk(windows,2);
        if (QueryDosDeviceW(disk.c_str(),drive,4096) && !name.compare(0,wcslen(drive),drive))
            name.replace(0,wcslen(drive),disk);
    }
    record(child.label+" dll="+utf8(name));
    ++child.loads;
    W lower = name;
    CharLowerBuffW(lower.data(),static_cast<DWORD>(lower.size()));
    W leaf = fs::path(lower).filename().wstring();
    for (auto prefix : {L"rustc",L"rust_",L"cargo",L"node.",L"libnode",L"llvm",L"libllvm",L"clang",L"link."})
        require(lower.find(L"\\.cargo\\") == W::npos && lower.find(L"\\.rustup\\") == W::npos
                && leaf.find(prefix) != 0,"toolchain library loaded");
    if (!device) {
        wchar_t windows[MAX_PATH + 1]{};
        auto n = GetWindowsDirectoryW(windows,MAX_PATH);
        if (!n || n >= MAX_PATH) fail("Windows root");
        W prefix = W(windows)+L"\\";
        require(_wcsnicmp(name.c_str(),prefix.c_str(),prefix.size()) == 0,
                "dependency outside the declared OS tree");
    }
}
// The only exception to the one-process policy is the approved protocol
// fixture. Verify its image handle before the initial event is continued.
void bind_service(Child& child, const DEBUG_EVENT& event) {
    auto info = event.u.CreateProcessInfo;
    require(!child.pid && info.hFile && info.hProcess, "missing or repeated service image");
    BY_HANDLE_FILE_INFORMATION installed{}, loaded{};
    if (!GetFileInformationByHandle(child.exe.get(),&installed)
        || !GetFileInformationByHandle(info.hFile,&loaded)) fail("service image identity");
    require(installed.nNumberOfLinks == 1
        && installed.dwVolumeSerialNumber == loaded.dwVolumeSerialNumber
        && installed.nFileIndexLow == loaded.nFileIndexLow
        && installed.nFileIndexHigh == loaded.nFileIndexHigh, "unexpected service image");
    if (!DuplicateHandle(GetCurrentProcess(),info.hProcess,GetCurrentProcess(),&child.process.value,
        0,FALSE,DUPLICATE_SAME_ACCESS)) fail("retain service process");
    child.pid = event.dwProcessId;
    child.label = "fixture";
    record("fixture pid="+std::to_string(child.pid));
}
void audit_children(Child& writer, Child& reader, ULONGLONG until, bool device, bool service) {
    while (!writer.exited || (reader.pid && !reader.exited)) {
        require(GetTickCount64() < until,"verification deadline elapsed");
        DEBUG_EVENT event{};
        if (!WaitForDebugEventEx(&event,1000)) {
            if (GetLastError() == ERROR_SEM_TIMEOUT) continue;
            fail("wait for loader event");
        }
        if (service && event.dwProcessId != writer.pid && event.dwDebugEventCode == CREATE_PROCESS_DEBUG_EVENT)
            bind_service(reader,event);
        Child& child = event.dwProcessId == writer.pid ? writer : reader;
        require(child.pid && event.dwProcessId == child.pid,"unknown process received");
        DWORD action = DBG_CONTINUE;
        bool end = false;
        switch (event.dwDebugEventCode) {
        case CREATE_PROCESS_DEBUG_EVENT:
            if (event.u.CreateProcessInfo.hFile) CloseHandle(event.u.CreateProcessInfo.hFile);
            break;
        case LOAD_DLL_DEBUG_EVENT:
            library(child,event.u.LoadDll,device && child.pid == writer.pid);
            break;
        case EXIT_PROCESS_DEBUG_EVENT: end = true; break;
        case EXCEPTION_DEBUG_EVENT: {
            auto code = event.u.Exception.ExceptionRecord.ExceptionCode;
            if (code == EXCEPTION_BREAKPOINT && event.u.Exception.dwFirstChance && !child.initial) {
                child.initial = true;
            } else {
                if (!event.u.Exception.dwFirstChance) record(child.label+" unhandled="+std::to_string(code));
                action = DBG_EXCEPTION_NOT_HANDLED;
            }
            break;
        }
        default: break;
        }
        if (!ContinueDebugEvent(event.dwProcessId,event.dwThreadId,action)) fail("continue load event");
        if (end) {
            child.finish();
            require(child.code == event.u.ExitProcess.dwExitCode,"debugger exit status mismatch");
            require(child.loads && child.initial,"missing loader evidence");
        }
    }
}

int run(const Args& argv) {
    require(argv.size() >= 6,"launch ROOT LABEL MS audit|device|measure|service|input PIN EXE [ARG...] [:: PIN READER ARG...]");
    auto root = fs::absolute(fs::path(argv[0])).lexically_normal();
    auto label = argv[1];
    require(!label.empty() && label.size() < 128 && label.find_first_not_of(
            L"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789_-") == W::npos,"bad label");
    tree(root);
    for (auto dir : {"empty","logs","tmp"}) ordinary(root/dir,true);
    require(fs::is_empty(root/"empty"), "nonempty search path");
    auto log = root / "logs" / label;
    evidence.reset(output(log.wstring()+L".log",false));
    const auto start = GetTickCount64();
    auto mode = argv[3];
    bool audit = mode != L"measure";
    bool service = mode == L"service";
    bool input = mode == L"input";
    require(!audit || service || input || mode == L"audit" || mode == L"device", "bad launch mode");
    require(argv[2].find_first_not_of(L"0123456789") == W::npos,"bad time limit");
    auto ms = std::stoull(argv[2]);
    require(ms > 0 && ms <= 86400000,"time limit outside one day");
    record("start mode="+utf8(mode)+" timeout_ms="+utf8(argv[2])+" environment=private path=empty jobs="+(service?"fixture":"single")+
           (audit?" debug-events=on _NO_DEBUG_HEAP=1":" debug-events=off"));
    auto marker = std::find(argv.begin()+4,argv.end(),L"::");
    bool pipe = !service && !input && marker != argv.end();
    require(!pipe || audit,"measurement cannot include a second process");
    Handle in(CreateFileW(L"NUL",GENERIC_READ,FILE_SHARE_READ|FILE_SHARE_WRITE,&inherit,
                          OPEN_EXISTING,FILE_ATTRIBUTE_NORMAL,nullptr));
    Handle out(output(log.wstring()+L".out"));
    Handle read,write;
    Child writer,reader;
    if (input) {
        require(marker != argv.end() && argv.end()-marker == 3 && !marker[2].empty()
                && marker[2].size() < 128 && marker[2].find_first_not_of(
                L"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789_-") == W::npos,
                "named input required");
        auto data = root / marker[2];
        ordinary(data,false);
        in.reset(CreateFileW(data.c_str(),GENERIC_READ,FILE_SHARE_READ,&inherit,OPEN_EXISTING,
                            FILE_FLAG_OPEN_REPARSE_POINT,nullptr));
        require(Digest().file(in.get()) == marker[1],"stdin changed");
        LARGE_INTEGER startOfFile{};
        if (!SetFilePointerEx(in.get(),startOfFile,nullptr,FILE_BEGIN)) fail("rewind private input");
        record("input pin="+utf8(marker[1]));
    }
    if (service) {
        require(marker != argv.end() && argv.end()-marker == 3 && marker[2] == L"bin/protocol.exe",
                "protocol fixture required");
        auto fixture = root / marker[2];
        tree(fixture.parent_path());
        ordinary(fixture,false);
        reader.exe.reset(CreateFileW(fixture.c_str(),GENERIC_READ,FILE_SHARE_READ,nullptr,OPEN_EXISTING,
                                    FILE_FLAG_OPEN_REPARSE_POINT,nullptr));
        require(Digest().file(reader.exe.get()) == marker[1],"service fixture changed");
        record("fixture pin="+utf8(marker[1]));
    }
    if (pipe) {
        if (!CreatePipe(&read.value,&write.value,&inherit,1u<<20)) fail("observation pipe");
        reader.start(root,log.wstring()+L".reader",Args(marker+1,argv.end()),read.get(),out.get(),true,"reader");
        read.reset();
    }
    writer.start(root,log,Args(argv.begin()+4,marker),in.get(),pipe?write.get():out.get(),audit,"writer",service);
    in.reset();
    write.reset();
    out.reset();
    if (audit) {
        audit_children(writer,reader,start+ms,mode == L"device",service);
        if (service) require(reader.exited, "protocol fixture did not run");
    } else {
        require(WaitForSingleObject(writer.process.get(),static_cast<DWORD>(ms)) == WAIT_OBJECT_0,
            "measurement deadline elapsed");
        writer.finish();
    }
    writer.confirm_job(service ? 2 : 1,start+ms);
    if (pipe) reader.confirm_job(1,start+ms);
    record("joined elapsed_ms="+std::to_string(GetTickCount64()-start));
    if (pipe) require(reader.code == 0,"observation checker rejected stream");
    require(writer.code < 125,"unexpected process status");
    return static_cast<int>(writer.code);
}
int wmain(int argc, wchar_t** argv) {
    try { return run(Args(argv+1,argv+argc)); }
    catch (const std::exception& e) {
        try { if (evidence.value) record("failed "+std::string(e.what())); } catch (...) {}
        std::cerr << "launch: " << e.what() << '\n';
        return 125;
    }
}
