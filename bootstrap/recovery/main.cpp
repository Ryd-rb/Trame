#include "source_binding.hpp"
#include "hardware.hpp"
#include "derivation_process.hpp"
#include "scope.hpp"
#include "preview.hpp"
#ifndef RECOVERY_VERIFY_ONLY
#include "historical.hpp"
#include "trials.hpp"
#endif
#include <cstdio>
#ifdef _WIN32
#include <fcntl.h>
#include <io.h>
#endif

namespace {
std::string quote(const std::string& value) {
    std::string out = "'";
    for (unsigned char c : value) {
        if (c == '\\' || c == '\'') { out.push_back('\\'); out.push_back(static_cast<char>(c)); }
        else if (c == '\n') out += "\\n";
        else if (c == '\r') out += "\\r";
        else if (c == '\t') out += "\\t";
        else if (c < 32 || c == 127) {
            static const char* hex = "0123456789abcdef";
            out += "\\u{"; if (c >= 16) out.push_back(hex[c>>4]); out.push_back(hex[c&15]); out.push_back('}');
        } else out.push_back(static_cast<char>(c));
    }
    return out+"'";
}
void success(const std::string& operation, uint64_t ticks = 0) {
    std::cout << "!1 (format trame.recovery-result/1 operation " << operation << " status development-pass completed " << ticks << ")\n";
}
void usage() {
    throw recovery::Error("invalid-input",0,0,
        "usage: recovery COMMAND ...; see the recovery README.md for the current command inventory and exact arguments");
}
std::vector<uint32_t> finite_bounds(int argc,char** argv,int start) {
    std::vector<uint32_t> result;
    for(int j=start;j<argc;++j){std::string value=argv[j];if(value.empty() || (value.size()>1 && value[0]=='0'))recovery::reject(0,0,"noncanonical finite bound");uint64_t n=0;for(unsigned char c:value){if(c<'0' || c>'9' || n>(UINT64_C(2147483647)-(c-'0'))/10)recovery::reject(0,0,"finite bound outsidei32");n=n*10+c-'0';}result.push_back(static_cast<uint32_t>(n));}
    return result;
}
}
int main(int argc, char** argv) {
    using namespace recovery;
    bool binary_output = false;
    bool rv_command = argc>1 && (std::string(argv[1])=="rv-bundle" || std::string(argv[1])=="rv-request");
    try {
        if (argc < 2) usage();
        std::string command = argv[1];
#ifdef RECOVERY_VERIFY_ONLY
        static const std::set<std::string> verification_commands={"check","check-bound","words","target","um16","w1","m2","compare","source-v2","kernel-source","kernel-correspondence","finite-source","finite-kernel","graphics","device","device-source","surface-source","surface-correspondence","surface-predicates","surface-witness","surface-trials","surface","application-target","systems-source","systems","systems-compare","web-rules-source","web-rules-guards","web-rules-correspondence","web-rules-wasm","web-module-source","web-module-wasm","web-module-replay","generations","compare-packages","rv-bundle","rv-request","generations-bound","application-bound","application-training","syntax","migration","source-bound","derivation","scope","preview"};
        if(!verification_commands.count(command))unsupported(0,0,"this separately built verification runner admits read-only verification commands only");
#endif
        if(command=="trials") {
#ifndef RECOVERY_VERIFY_ONLY
            if(argc!=5)usage();
            auto result=trials(fs::u8path(argv[2]),fs::u8path(argv[3]),fs::u8path(argv[4]));
            std::cout<<"!1 (format trame.recovery-result/1 operation trials status observed calls "<<result.calls<<" completed "<<result.ticks<<" bytes "<<result.bytes<<")\n";
            std::cout.flush();if(!std::cout)throw Error("io",0,0,"cannot write trials observation summary");
#else
            unsupported(0,0,"raw trials require the separate full development recovery runner");
#endif
        }else if(command=="historical") {
#ifndef RECOVERY_VERIFY_ONLY
            return historical_cli(argc,argv);
#else
            unsupported(0,0,"historical campaigns require the separate full development recovery runner");
#endif
        }else if(command=="preview") {
            return preview_cli(argc,argv);
        }else if(command=="scope") {
            return scope_cli(argc,argv);
        }else if(command=="derivation") {
            return derivation_cli(argc,argv);
        }else if(command=="source-bound") {
            if(argc<5 || (argc-5)%2)usage();std::vector<std::pair<std::string,fs::path>> flags;for(int j=5;j<argc;j+=2)flags.emplace_back(argv[j],fs::u8path(argv[j+1]));auto selected=source_bound_options(argv[2],fs::u8path(argv[3]),fs::u8path(argv[4]),flags);success(command,source_bound(selected));
        }else if(command=="syntax") {
            if(argc!=3)usage();source_syntax(read_file(fs::u8path(argv[2]),4194304));success("revision2-syntax");
        }else if(command=="migration") {
            if(argc!=4)usage();source_migration(read_file(fs::u8path(argv[2]),4194304),read_file(fs::u8path(argv[3]),4194304));success("exact-source-migration");
        }else if(command=="application-bound") {
            if(argc!=6)usage();success(command,application_bound(fs::u8path(argv[2]),fs::u8path(argv[3]),fs::u8path(argv[4]),fs::u8path(argv[5])));
        }else if(command=="application-training") {
            if(argc!=8)usage();auto sources=read_file(fs::u8path(argv[2]),20971520),lengths=read_file(fs::u8path(argv[3]),4194304),descriptor=read_file(fs::u8path(argv[4]),4194304),player=read_file(fs::u8path(argv[5]),4194304),linked=read_file(fs::u8path(argv[6]),4194304),feedback=read_file(fs::u8path(argv[7]),4194304);success(command,application_training(sources,lengths,descriptor,player,linked,feedback));
        }else if(command=="rv-bundle" || command=="rv-request") {
            if(argc!=(command=="rv-bundle"?3:4))usage();success(command,command=="rv-bundle"?rv_bundle(fs::u8path(argv[2])):rv_request(fs::u8path(argv[2]),fs::u8path(argv[3])));
        }else if(command=="generations-bound") {
            if(argc<7 || argc>17)usage();auto sources=read_file(fs::u8path(argv[2]),20971520),lengths=read_file(fs::u8path(argv[3]),4194304),descriptor=read_file(fs::u8path(argv[4]),4194304);int end=argc;std::vector<uint8_t> binding;bool selected=argc>=9 && std::string(argv[argc-2])=="--binding";if(selected){binding=read_file(fs::u8path(argv[argc-1]),4194304);end-=2;}std::vector<fs::path> paths;for(int j=5;j<end;++j)paths.push_back(fs::u8path(argv[j]));success(command,generations_bound(sources,lengths,descriptor,paths,selected?&binding:nullptr));
        }else if(command=="hardware") {
            if(argc!=3)usage();auto result=original_hardware(fs::u8path(argv[2]));std::cout<<"!1 (format trame.recovery-result/1 operation original-hardware status development-pass completed "<<result.ticks<<" calls "<<result.calls<<" ports "<<result.ports<<" faults "<<result.faults<<" source "<<atom(hardware_digest())<<")\n";
        }else if(command=="libraries") {
            if(argc!=3)usage();auto result=original_libraries(fs::u8path(argv[2]));std::cout<<"!1 (format trame.recovery-result/1 operation original-libraries status development-pass completed "<<result.ticks<<" calls "<<result.calls<<" source "<<atom(result.identity)<<" conditionals "<<result.conditionals<<" outcomes "<<result.outcomes<<")\n";
        }else if(command=="corpus") {
            if(argc!=4)usage();success("original-compiler-corpus",original_corpus(fs::u8path(argv[2]),fs::u8path(argv[3])));
        }else if(command=="web-module-source" || command=="web-module-wasm" || command=="web-module-replay") {
            if(argc!=(command=="web-module-source"?4:command=="web-module-wasm"?7:8))usage();auto subject=web_module_source(read_file(fs::u8path(argv[2]),4194304),read_file(fs::u8path(argv[3]),4194304));uint64_t ticks=0;if(command!="web-module-source"){auto wasm=read_file(fs::u8path(argv[4]),4194304),map=read_file(fs::u8path(argv[5]),16777216),sites=read_file(fs::u8path(argv[6]),4194304);if(command=="web-module-wasm")verify_web_module_wasm(subject,wasm,map,sites);else{auto raw=read_file(fs::u8path(argv[7]),67108864);auto root=Parser(as_text(raw),0).record();web_fields(root,{"format","records"});if(string(root.field("format",0),0)!="trame.web-replay/1")reject(0,0,"module replay format differs");std::vector<std::vector<uint8_t>> records;std::vector<uint64_t> captures;for(auto& row:list(root.field("records",0),0)){arity(row,2,0);records.push_back(scheduled_hex(row.items[0]));captures.push_back(numeric(row.items[1]));}ticks=replay_web_module(subject,wasm,map,sites,records,captures);}}success(command,ticks);
        }else if(command=="web-rules-correspondence" || command=="web-rules-wasm") {
            if(argc!=(command=="web-rules-wasm"?7:4))usage();auto subject=WebRulesReader().read(read_file(fs::u8path(argv[2]),4194304));auto expansion=read_file(fs::u8path(argv[3]),4194304);if(command=="web-rules-wasm")verify_web_wasm(subject,expansion,read_file(fs::u8path(argv[4]),4194304),read_file(fs::u8path(argv[5]),16777216),read_file(fs::u8path(argv[6]),4194304));else checked_web_expansion(subject,expansion);success(command);
        }else if(command=="generations") {
            if(argc<5 || argc>13)usage();std::vector<fs::path> paths;for(int j=3;j<argc;++j)paths.push_back(fs::u8path(argv[j]));success("generations",generations(fs::u8path(argv[2]),paths));
        }else if(command=="compare-packages") {
            if(argc!=7 && argc!=8)usage();auto sources=read_file(fs::u8path(argv[2]),20971520),lengths=read_file(fs::u8path(argv[3]),4194304),descriptor=read_file(fs::u8path(argv[4]),4194304);std::vector<uint8_t> player;if(argc==8)player=read_file(fs::u8path(argv[7]),4194304);success("compare-packages",compare_packages(sources,lengths,descriptor,fs::u8path(argv[5]),fs::u8path(argv[6]),argc==8?&player:nullptr));
        }else if(command=="web-rules-source" || command=="web-rules-guards") {
            if(argc!=3)usage();auto subject=WebRulesReader().read(read_file(fs::u8path(argv[2]),4194304));success(command,command=="web-rules-guards"?prove_web_guards(subject):0);
        }else if(command=="exercise") {
            if(argc!=4)usage();success("exercise",exercise(fs::u8path(argv[2]),fs::u8path(argv[3])));
        }else if(command=="systems" || command=="systems-source" || command=="systems-compare") {
            if(command=="systems-source" ? argc!=4 && argc!=5 : command=="systems" ? argc!=7 && argc!=8 : argc!=6 && argc!=7)usage();auto raw=read_file(fs::u8path(argv[2]),4194304);auto lengths=lengths_file(fs::u8path(argv[3]));std::vector<uint8_t> job={'!','1',' ','~'},descriptor;if(argc>4)job=read_file(fs::u8path(argv[4]),67108864);bool has_descriptor=command=="systems"?argc==8:command=="systems-compare"?argc==7:false;if(has_descriptor)descriptor=read_file(fs::u8path(argv[argc-1]),4194304);auto source=has_descriptor?scheduled_bound_subject(raw,lengths,descriptor):scheduled_subject(raw,lengths);auto product=scheduled_product(source,job,has_descriptor?&descriptor:nullptr);
            if(command!="systems-source"){auto result=read_file(fs::u8path(argv[5]),4194304);compare_bytes(result,reinterpret_cast<const uint8_t*>(product.result.data()),product.result.size(),"canonical independently replayed scheduled result");if(command=="systems"){auto events=read_file(fs::u8path(argv[6]),67108864);compare_bytes(events,product.events.data(),product.events.size(),"scheduled ordered event stream and exact end");}else{
#ifdef _WIN32
                if(_setmode(_fileno(stdin),_O_BINARY)==-1)throw Error("io",0,0,"cannot set binary stdin");
#endif
                auto input_bytes=standard_input_bytes();compare_scheduled_events(product.events,std::cin,input_bytes.get());
            }}success(command,product.ticks);
        }else if(command=="check-bound") {
            if(argc!=6 && argc!=7)usage();auto sources=read_file(fs::u8path(argv[2]),20971520),lengths=read_file(fs::u8path(argv[3]),4194304),descriptor=read_file(fs::u8path(argv[4]),4194304);PackageBindings inputs{&sources,&lengths,&descriptor};std::vector<uint8_t> player;if(argc==7)player=read_file(fs::u8path(argv[6]),4194304);check_package(fs::u8path(argv[5]),argc==7?&player:nullptr,&inputs);success("check-bound-original-inputs");
        }else if(command=="application-target") {
            if(argc!=9)usage();auto parts=application_parts(read_file(fs::u8path(argv[2]),20971520),lengths_file(fs::u8path(argv[3])));auto player=read_file(fs::u8path(argv[4]),4194304);auto input=bound_application_inputs(parts,player);verify_application_target(input,read_file(fs::u8path(argv[5]),4194304),player,read_file(fs::u8path(argv[6]),67108864),read_file(fs::u8path(argv[7]),16777216),read_file(fs::u8path(argv[8]),4194304));success("application-native-correspondence");
        }else if(command=="surface" || command=="surface-source" || command=="surface-correspondence" || command=="surface-predicates" || command=="surface-witness" || command=="surface-trials") {
            int expected=command=="surface-source"?5:command=="surface" || command=="surface-witness" || command=="surface-trials"?7:6;if(argc!=expected)usage();auto parts=application_parts(read_file(fs::u8path(argv[2]),20971520),lengths_file(fs::u8path(argv[3])));auto player=read_file(fs::u8path(argv[4]),4194304);auto input=bound_application_inputs(parts,player);if(!input.surface)reject(0,0,"surface command requires !a2 input");
            if(command=="surface"){verify_surface_payload(input,read_file(fs::u8path(argv[5]),4194304),player,read_file(fs::u8path(argv[6]),67108864));success("surface-payload-correspondence");}
            else{auto subject=SurfaceReader().read(input.subjects,input.guide.empty()?nullptr:&input.guide);if(command=="surface-source")success("surface-source-graph-types");else{auto expanded=surface_expansion(subject,read_file(fs::u8path(argv[5]),4194304),player);if(command=="surface-correspondence"){prove_surface_predicates(subject,expanded);success("surface-expansion-finite");}else{
#ifdef _WIN32
                if(_setmode(_fileno(stdin),_O_BINARY)==-1)throw Error("io",0,0,"cannot set binary stdin");
#endif
                auto input_bytes=standard_input_bytes();BinaryObservation observations(*input_bytes);
                if(command=="surface-predicates"){prove_surface_predicates(subject,expanded,&observations);success("surface-native-predicates");}
                else{auto graphics=read_file(fs::u8path(argv[6]),4194304);verify_graphics(input.subjects.back(),graphics);
                    if(command=="surface-witness"){SurfaceCoverage inventory(subject);prove_surface_predicates(subject,expanded,nullptr,[&](size_t fn,uint64_t at,bool direction){inventory.observe(fn,at,direction);});SurfaceReplay replay(subject,expanded,&inventory);replay.witness(observations,graphics);inventory.complete();}
                    else{SurfaceReplay replay(subject,expanded);replay.trials(observations,graphics);}success(command);
                }
            }}}
        }else if(command=="device" || command=="device-source") {
            if(argc!=(command=="device"?6:5))usage();auto parts=application_parts(read_file(fs::u8path(argv[2]),20971520),lengths_file(fs::u8path(argv[3])));auto input=bound_application_inputs(parts,read_file(fs::u8path(argv[4]),4194304));if(input.surface)reject(0,0,"device command requires !d2 input");if(command=="device"){verify_device_payload(input.subjects,read_file(fs::u8path(argv[5]),67108864));success("device-payload-correspondence");}else{auto subject=DeviceReader().read(input.subjects);ComputeSourceChecker(subject).check();success("device-source-graph-types");}
        }else if(command=="graphics") {
            if(argc!=4)usage();verify_graphics(read_file(fs::u8path(argv[2]),4194304),read_file(fs::u8path(argv[3]),4194304));success("graphics-correspondence");
        }else if(command=="finite-kernel") {
            if(argc<6 || argc>13)usage();auto checked=checked_kernel(read_file(fs::u8path(argv[2]),4194304),read_file(fs::u8path(argv[3]),4194304));auto total=prove_kernel_expansion(checked,argv[4],finite_bounds(argc,argv,5));success("finite-kernel-expansion",total);
        }else if(command=="kernel-correspondence") {
            if(argc!=4)usage();checked_kernel(read_file(fs::u8path(argv[2]),4194304),read_file(fs::u8path(argv[3]),4194304));success("kernel-correspondence");
        }else if(command=="finite-source") {
            if(argc<5 || argc>12)usage();auto parsed=Revision2Reader(as_text(read_file(fs::u8path(argv[2]),4194304))).read();auto program=KernelChecker().check(parsed);PureKernelEvaluator evaluator(program);auto cases=evaluator.prove(argv[3],finite_bounds(argc,argv,4));success("finite-original-source",cases);
        }else if(command=="kernel-source") {
            if(argc!=3)usage();auto parsed=Revision2Reader(as_text(read_file(fs::u8path(argv[2]),4194304))).read();KernelChecker().check(parsed);success("kernel-source-types");
        }else if(command=="source-v2") {
            if(argc!=3)usage();Revision2Reader(as_text(read_file(fs::u8path(argv[2]),4194304))).read();success("source-v2-syntax");
        }else if(command=="check") {
            if(argc==3)check_package(fs::u8path(argv[2]));else if(argc==4){auto player=read_file(fs::u8path(argv[3]),4194304);check_package(fs::u8path(argv[2]),&player);}else if(argc==5)check_legacy(fs::u8path(argv[2]),fs::u8path(argv[3]),fs::u8path(argv[4]));else usage();success("check");
        }else if(command=="bootstrap" || command=="produce") {
            if(argc!=4)usage();auto ticks=bootstrap(fs::u8path(argv[2]),fs::u8path(argv[3]));success(command,ticks);
        }else if(command=="m2") {
            if(argc!=5)usage();verify_m2(argv[2],fs::u8path(argv[3]),fs::u8path(argv[4]));success("m2");
        } else if (command == "um16" || command == "w1") {
            if (argc != 4) usage();
            if (command=="um16") verify_um16(fs::u8path(argv[2]),fs::u8path(argv[3])); else verify_w1(fs::u8path(argv[2]),fs::u8path(argv[3]));
            success(command);
        } else if (command == "freeze") {
            if (argc != 4) usage(); freeze_sources(fs::u8path(argv[2]),fs::u8path(argv[3])); success("freeze");
        } else if (command == "words") {
            if (argc != 7) usage(); auto p = source_program(fs::u8path(argv[2]),fs::u8path(argv[3]));
            check_words(p,fs::u8path(argv[4]),fs::u8path(argv[5]),fs::u8path(argv[6])); success("words");
        } else if (command == "target") {
            if (argc != 7) usage(); auto p = source_program(fs::u8path(argv[2]),fs::u8path(argv[3]));
            verify_target(p,fs::u8path(argv[4]),fs::u8path(argv[5]),fs::u8path(argv[6])); success("target");
        } else if (command == "reproduce") {
            if(argc!=5 && argc!=6)usage();auto raw=read_file(fs::u8path(argv[2]),4194304),lengths=read_file(fs::u8path(argv[3]),4194304);auto p=SourceDecoder().decode(as_text(raw),word_file(lengths));std::vector<uint8_t> descriptor;if(argc==6){descriptor=read_file(fs::u8path(argv[5]),4194304);check_source_descriptor(p,descriptor);}auto directory=fs::u8path(argv[4]);auto completed=reproduce(p,directory);if(argc==6){write_file(directory/"sources.bin",raw);write_file(directory/"lengths.bin",lengths);write_file(directory/"input.trc",descriptor);auto manifest=manifest_bytes(directory,"windows-x64");write_file(directory/"manifest.trc",reinterpret_cast<const uint8_t*>(manifest.data()),manifest.size());PackageBindings original{&raw,&lengths,&descriptor};check_package(directory,nullptr,&original);}success("reproduce",completed);
        } else if (command == "events" || command == "compare") {
            if (argc != (command == "events" ? 5 : 4)) usage();
            auto p = source_program(fs::u8path(argv[2]),fs::u8path(argv[3]));
            std::ofstream output; std::ostream* out = nullptr;std::unique_ptr<ByteInput> buffered;
            if (command == "events") {
                if (std::string(argv[4]) == "-") {
                    binary_output = true;
#ifdef _WIN32
                    if (_setmode(_fileno(stdout),_O_BINARY) == -1) throw Error("io",0,0,"cannot set binary stdout");
#endif
                    out = &std::cout;
                } else {
                    auto path = fs::u8path(argv[4]);
                    if (fs::exists(path)) throw Error("io",0,0,"refusing existing event output");
                    output.open(path,std::ios::binary|std::ios::out|std::ios::trunc);
                    if (!output) throw Error("io",0,0,"cannot create event output");
                    out = &output;
                }
            } else {
#ifdef _WIN32
                if (_setmode(_fileno(stdin),_O_BINARY) == -1) throw Error("io",0,0,"cannot set binary stdin");
#endif
                buffered=standard_input_bytes();
            }
            EventSink sink(out,nullptr,buffered.get()); BuildRun build = execute_build(p,sink);
            if (out) { out->flush(); if (!*out) throw Error("io",0,0,"event output flush failed"); }
            // Events include the exact terminal fault or compiler status; they do not imply successful compilation.
            if (!binary_output) success(command,build.execution.completed);
        } else usage();
        return 0;
    } catch (const Error& e) {
        std::cerr << "!1 (format trame.recovery-result/1 status " << e.kind << " part " << e.part << " offset " << e.offset << " message " << quote(e.what()) << ")\n";
        if(rv_command)return e.kind=="io"?6:e.kind=="unsupported"?5:4;
        return e.kind == "unsupported" ? 3 : 2;
    } catch (const std::bad_alloc&) {
        std::cerr << "!1 (format trame.recovery-result/1 status unresolved message 'host allocation exhausted')\n"; return rv_command?5:3;
    } catch (const std::exception& e) {
        std::cerr << "!1 (format trame.recovery-result/1 status internal message " << quote(e.what()) << ")\n"; return rv_command?5:4;
    }
}
