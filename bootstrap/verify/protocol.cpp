// Public protocol fixture only. No package access, trial or release authority.
#define WIN32_LEAN_AND_MEAN
#define NOMINMAX
#include <windows.h>
#include <algorithm>
#include <array>
#include <string>
#include <string_view>

using W = std::wstring;
using S = std::string;

static bool put(DWORD channel, const S& data) {
    auto h = GetStdHandle(channel);
    size_t i = 0;
    while (i < data.size()) {
        DWORD n = 0;
        if (!WriteFile(h,data.data()+i,static_cast<DWORD>(data.size()-i),&n,nullptr) || !n)
            return false;
        i += n;
    }
    return true;
}
static S message() {
    std::array<char,1025> buf{};
    DWORD i = 0;
    while (i < buf.size()) {
        DWORD n = 0;
        if (!ReadFile(GetStdHandle(STD_INPUT_HANDLE),buf.data()+i,static_cast<DWORD>(buf.size())-i,&n,nullptr)) {
            if (GetLastError() == ERROR_BROKEN_PIPE) break;
            return {};
        }
        if (!n) break;
        i += n;
    }
    S text(buf.data(),i);
    const S head = "!1 (format trame.invoke/1 nonce ";
    if (i > 1024 || text.compare(0,head.size(),head) || text.back()!=')') return {};
    S nonce = text.substr(head.size(),text.size()-head.size()-1);
    if (nonce.empty() || nonce.size() > 96
        || nonce.find_first_not_of("abcdefghijklmnopqrstuvwxyz0123456789-") != S::npos) return {};
    return nonce;
}
static bool absolute(const W& name, const W& tail) {
    return name.size() > tail.size()+2 && name[1] == L':' && name[2] == L'\\'
        && !name.compare(name.size()-tail.size(),tail.size(),tail);
}
static S artifact(const S& name) {
    return "(sha256 " + S(64,'a') + " name " + name + " bytes 7)";
}
int wmain(int argc, wchar_t** argv) {
    wchar_t buffer[32768]{};
    if (GetEnvironmentVariableW(L"PATH",buffer,32768)
        || GetEnvironmentVariableW(L"USERPROFILE",buffer,32768)
        || GetEnvironmentVariableW(L"TEMP",buffer,32768)) return 90;
    if (!GetCurrentDirectoryW(32768,buffer) || W(argv[0]) != W(buffer)+L"\\protocol.exe") return 91;
    auto nonce = message();
    if (nonce.empty() || argc < 3) return 92;
    W cmd = argv[1], arg = argv[2];
    S run = "public-run", diagnostics = "[]", value;
    int status = 0;
    if (cmd==L"build" && argc==9 && absolute(arg,L"my objective") && W(argv[3])==L"--source"
        && absolute(argv[4],L"src\\..\\space x.trame") && W(argv[5])==L"--target"
        && W(argv[6])==L"web" && W(argv[7])==L"--out" && absolute(argv[8],L"new result\\")) {
        value = artifact("manifest");
    } else if (cmd==L"run" && argc==4 && absolute(arg,L"the package") && W(argv[3])==L"65535") {
        value = "(ticks 64 result [7 10 65535])";
    } else if (cmd==L"replay" && argc==3 && absolute(arg,L"the package")) {
        value = artifact("verdict");
    } else if (cmd==L"analyze" && argc==7 && arg==L"task1"
               && W(argv[3])==L"--scope" && absolute(argv[4],L"my scope")
               && W(argv[5])==L"--out" && absolute(argv[6],L"my report")) {
        run = "task1";
        value = artifact("report");
    } else if (cmd==L"explain" && argc==3 && !arg.empty() && arg.size() <= 96) {
        run.clear();
        for (wchar_t ch : arg) {
            bool ordinary = (ch >= L'a' && ch <= L'z') || (ch >= L'0' && ch <= L'9');
            if (!ordinary && (run.empty() || (ch != L'.' && ch != L'_' && ch != L'-'))) return 93;
            run.push_back(static_cast<char>(ch));
        }
        value = artifact(arg==L"role" ? "manifest" : "report");
        if (arg==L"nonce") nonce = "stale";
        if (arg==L"wrong") run = "different";
        if (arg==L"pressure" || arg==L"limit") {
            if (!put(STD_ERROR_HANDLE,S(arg==L"limit"?65537:65536,'e'))) return 94;
        }
        if (arg==L"oversized") {
            put(STD_OUTPUT_HANDLE,S(4194305,'x'));
            return 0;
        }
        if (arg==L"refused" || arg==L"pressure") {
            status = 5;
            diagnostics = "[(witness ~ input 7 detail 'retained \\u{3bb}\\nresult' code goal.open)]";
            value = "~";
        }
    } else return 93;
    S out = "!1 (nonce " + nonce + " format trame.host-result/1 outcome (value " + value +
        " run " + run + " format trame.result/1 exit " + std::to_string(status) + " diagnostics " + diagnostics;
    if (arg == L"duplicate") out += " 'r\\u{75}n' duplicate";
    if (arg == L"extra") out += " unknown 1";
    out += "))";
    if (arg == L"tail") out += "!";
    if (!put(STD_OUTPUT_HANDLE,out)) return 95;
    return arg==L"mismatch" ? 6 : status;
}
