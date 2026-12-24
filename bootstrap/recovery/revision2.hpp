#pragma once
#include "compact.hpp"
#include <set>
#include <functional>

namespace recovery {
struct Revision2 {char profile;Node root;std::map<std::string,size_t> uses;std::set<uint64_t> function_forms;};
// Original source lexer and indentation reader. The only shared data with
// another implementation is the owner-designated public operation arity table.
class Revision2Reader {
    struct Token {enum Kind {Atom,Open,Close,Colon,Rows,Count,Semicolon} kind;Node value;bool quoted=false;size_t line=0,indent=0;uint64_t begin=0,end=0,count=0;};
    std::string source;std::vector<Token> tokens;size_t cursor=0;unsigned depth=0;char profile=0;
    std::map<std::string,size_t> functions,imports;std::set<std::string> used;std::set<uint64_t> function_forms;bool body=false;
    [[noreturn]] void bad(uint64_t at,const std::string& reason) const {reject(0,at,"revision2: "+reason);}
    static bool decimal(const std::string& s) {if(s.empty() || (s.size()>1 && s[0]=='0'))return false;for(unsigned char c:s)if(c<'0' || c>'9')return false;return true;}
    std::pair<std::string,int> operation(const std::string& s) const {
        if(profile=='c'){
            if(s=="gid" || s=="group" || s=="local" || s=="groups" || s=="popcount" || s=="firstbit")return {s,1};
            if(s=="atomMin" || s=="atomMax" || s=="atomAdd" || s=="atomOr" || s=="atomAnd" || s=="atomXor")return {s,3};
            if(s=="barrier")return {s,0};if(s=="launch" || s=="syncFor")return {s,4};
        }
        static const std::set<std::string> gpu_only={"float","int","floor","round","ceil","fract","sin","cos","exp2","sqrt","length","sat","clamp","mix","smooth","sample","pow","dot","step","image","vertex","fragment","poll","quit","present","draw","words"};
        if((profile=='k' || profile=='c') && gpu_only.count(s))return {s,-1};
        if((profile=='a' || profile=='d') && !(s=="words" || s=="image" || s=="poll" || s=="quit" || s=="present" || s=="draw"))return {s,-1};
        if(profile=='b' && s!="neg")return {s,-1};
        static const std::set<std::string> unary={"image","vertex","fragment","poll","quit","hex","neg","abs","inv","float","int","floor","round","ceil","fract","sin","cos","exp2","sqrt","length","sat"};
        static const std::set<std::string> binary={"let","set","while","get","words","add","sub","mul","div","rem","and","or","xor","lt","le","eq","ne","gt","ge","min","max","pow","dot","step"};
        static const std::set<std::string> ternary={"put","select","clamp","mix","smooth","sample"};
        if(unary.count(s))return {s,1};if(binary.count(s))return {s,2};if(ternary.count(s))return {s,3};
        if(s=="present" || s=="ret")return {s,0};if(s=="draw")return {s,7};if(s=="if")return {s,2};if(s=="otherwise")return {"if",3};if(s=="for")return {s,4};if(s=="return")return {"ret",1};
        if(s=="++")return {"addw",2};if(s=="--")return {"subw",2};if(s=="**")return {"mulw",2};if(s==">>>")return {"lsr",2};if(s==">>")return {"asr",2};if(s=="<<")return {"shl",2};if(s=="*/")return {"muldiv",3};
        if(profile=='g' && (s=="v2" || s=="v3" || s=="v4"))return {"f"+s.substr(1),s[1]-'0'};
        return {s,-1};
    }
    Node scalar(const std::string& text,uint64_t at) const {
        if(text=="++" || text=="--" || text=="**" || text==">>>" || text==">>" || text=="<<" || text=="*/"){Node n;n.kind=Node::String;n.text=text;return n;}
        if(profile=='g' || profile=='c'){
            bool negative=!text.empty() && text[0]=='-';size_t start=negative?1:0;size_t dot=text.find('.',start);
            if(dot!=std::string::npos && dot+1<text.size()){
                bool numeric=true;for(size_t j=start;j<text.size();++j)if(j!=dot && (text[j]<'0' || text[j]>'9'))numeric=false;
                if(numeric){Node n;n.kind=Node::String;n.text="f"+text;return n;}
            }
        }
        try {auto wrapped=Parser("!1 (x "+text+")",0).record();return wrapped.items[1];}catch(const Error&){bad(at,"invalid scalar spelling");}
    }
    void lex() {
        if(source.size()>4194304 || source.size()<4 || source[0]!='!' || source[2]!='2' || source[3]!=' ' || std::string("kgabcd").find(source[1])==std::string::npos)bad(0,"expected current revision2 header");profile=source[1];
        size_t at=4,line=0,indent=0;bool leading=false;
        while(at<source.size()){
            char c=source[at];if(c=='\t')bad(at,"tabs are forbidden");if(c=='\r' || c=='\n'){if(c=='\r'){if(at+1==source.size() || source[at+1]!='\n')bad(at,"bare CR");++at;}++at;++line;indent=0;leading=true;continue;}if(c==' '){if(leading)++indent;++at;continue;}leading=false;
            Token t;t.line=line;t.indent=indent;t.begin=at;
            if(c=='[' || c==']')bad(at,"brackets are not revision2 delimiters");
            if(c=='('){t.kind=Token::Open;++at;}else if(c==')'){t.kind=Token::Close;++at;}else if(c==';'){t.kind=Token::Semicolon;++at;}
            else if(c==':'){
                ++at;t.kind=Token::Colon;if(at<source.size() && source[at]==':'){++at;t.kind=Token::Rows;}
                else if(at<source.size() && source[at]>='0' && source[at]<='9'){size_t start=at;while(at<source.size() && source[at]>='0' && source[at]<='9')++at;auto count=source.substr(start,at-start);if(!decimal(count))bad(start,"noncanonical count");uint64_t n=0;for(char d:count){if(n>(250000-(d-'0'))/10)bad(start,"count bound");n=n*10+d-'0';}t.kind=Token::Count;t.count=n;}
            }else{
                t.kind=Token::Atom;t.quoted=c=='\'';size_t start=at;
                if(t.quoted){++at;bool closed=false;while(at<source.size()){if(source[at]=='\''){++at;closed=true;break;}if(source[at]=='\\'){++at;if(at==source.size())bad(at,"incomplete string escape");}++at;}if(!closed)bad(start,"unterminated quoted scalar");}
                else while(at<source.size() && source[at]!=' ' && source[at]!='\r' && source[at]!='\n' && source[at]!='\t' && source[at]!='(' && source[at]!=')' && source[at]!=';' && source[at]!='[' && source[at]!=']')++at;
                if(at==start)bad(at,"invalid token");auto text=source.substr(start,at-start);
                t.value=scalar(text,start);
            }
            t.end=at;t.value.begin=t.begin;t.value.end=t.end;tokens.push_back(std::move(t));if(tokens.size()>500000)bad(at,"source token capacity exceeds normalized value bound");
        }
    }
    Node literal() {if(cursor==tokens.size() || tokens[cursor].kind!=Token::Atom)bad(cursor==tokens.size()?source.size():tokens[cursor].begin,"expected scalar");return tokens[cursor++].value;}
    Node function() {
        Token head=tokens[cursor++];Node n;n.kind=Node::List;n.begin=head.begin;n.items.push_back(head.value);Node id=literal(),result=literal();name(id,0);std::string r=string(result,0);if(r=="i")result.text="i32";else if(r=="b")result.text="bool";else if(r=="v")result.text="void";else if(r=="m")result.text="buf";else if(r=="r")result.text="view";
        Node params;params.kind=Node::List;while(cursor<tokens.size() && tokens[cursor].kind==Token::Atom && tokens[cursor].line==head.line){Node p=literal();auto spelling=string(p,0);auto colon=spelling.find(':');if(colon!=std::string::npos && (colon+1==spelling.size() || spelling.find(':',colon+1)!=std::string::npos || !identifier(spelling.substr(colon+1))))bad(p.begin,"parameter annotation requires one nonempty type name");Node pair;pair.kind=Node::List;Node identifier_node=p;identifier_node.text=spelling.substr(0,colon);name(identifier_node,0);Node type_node=p;type_node.text=colon==std::string::npos?"i32":spelling.substr(colon+1);if(type_node.text=="i")type_node.text="i32";if(type_node.text=="b")type_node.text="bool";if(type_node.text=="m")type_node.text="buf";if(type_node.text=="r")type_node.text="view";pair.items={identifier_node,type_node};params.items.push_back(std::move(pair));}
        if(cursor==tokens.size() || tokens[cursor].line!=head.line || (tokens[cursor].kind!=Token::Colon && tokens[cursor].kind!=Token::Rows && tokens[cursor].kind!=Token::Count))bad(head.begin,"function body marker required on declaration line");
        bool prior=body;body=true;Node statements=value(false);body=prior;if(functions.count(id.text) || imports.count(id.text))bad(id.begin,"duplicate or locally redefined function/signature");functions.emplace(id.text,params.items.size());function_forms.insert(head.begin);n.items.push_back(std::move(id));n.items.push_back(std::move(result));n.items.push_back(std::move(params));n.items.push_back(std::move(statements));n.end=n.items.back().end;return n;
    }
    Node row() {
        size_t begin=cursor;Token head=tokens[cursor];if(head.kind==Token::Atom && !head.quoted && head.value.kind==Node::String && head.value.text=="fn")return function();
        Node n;n.kind=Node::List;n.begin=head.begin;Node first=literal();n.items.push_back(first);auto op=head.quoted?std::make_pair(first.text,-1):operation(first.text);if(op.second>=0)n.items[0].text=op.first;
        while(cursor<tokens.size() && tokens[cursor].kind!=Token::Semicolon && tokens[cursor].kind!=Token::Close){
            bool same_line=tokens[cursor].line==head.line;
            bool continued=cursor && tokens[cursor-1].line>head.line && tokens[cursor].indent==head.indent && (tokens[cursor].kind==Token::Colon || tokens[cursor].kind==Token::Rows || tokens[cursor].kind==Token::Count);
            if(!same_line && !continued)break;n.items.push_back(value(false));
        }
        if(op.second>=0 && n.items.size()!=static_cast<size_t>(op.second)+1)bad(head.begin,"row operation arity mismatch");auto known=functions.find(first.text);if(!head.quoted && known!=functions.end() && n.items.size()!=known->second+1)bad(head.begin,"row call arity mismatch");auto imported=imports.find(first.text);if(body && imported!=imports.end()){if(n.items.size()!=imported->second+1)bad(head.begin,"declared call width mismatch");used.insert(first.text);}
        n.end=tokens[cursor-1].end;if(cursor==begin)bad(head.begin,"empty row");return n;
    }
    Node layout(Token marker) {
        if(cursor==tokens.size() || tokens[cursor].line==marker.line || tokens[cursor].indent<=marker.indent)bad(marker.begin,"indented nonempty list required on next line");
        size_t indentation=tokens[cursor].indent;Node n;n.kind=Node::List;n.begin=marker.begin;
        while(cursor<tokens.size() && tokens[cursor].kind!=Token::Close && tokens[cursor].indent>=indentation){if(tokens[cursor].indent!=indentation)bad(tokens[cursor].begin,"inconsistent child indentation");size_t line=tokens[cursor].line;
            while(true){n.items.push_back(marker.kind==Token::Rows?row():value(false));if(cursor<tokens.size() && tokens[cursor].kind==Token::Semicolon){Token separator=tokens[cursor++];if(cursor==tokens.size() || tokens[cursor].line!=separator.line || tokens[cursor].kind==Token::Close || tokens[cursor].kind==Token::Semicolon)bad(separator.begin,"semicolon lacks following value");continue;}if(cursor<tokens.size() && tokens[cursor].line==line && tokens[cursor].kind!=Token::Close)bad(tokens[cursor].begin,"multiple values on a line require semicolon");break;}
        }
        n.end=tokens[cursor-1].end;return n;
    }
    Node value(bool data_head) {
        if(cursor==tokens.size())bad(source.size(),"expected value");if(depth++==128)bad(tokens[cursor].begin,"nesting exceeds128");Token t=tokens[cursor++];Node n;
        if(t.kind==Token::Open){n.kind=Node::Record;n.begin=t.begin;std::set<std::string> keys;while(cursor<tokens.size() && tokens[cursor].kind!=Token::Close){Node key=literal();if(key.kind!=Node::String || !keys.insert(key.text).second)bad(key.begin,"invalid or duplicate decoded map key");n.items.push_back(key);n.items.push_back(value(false));}if(cursor==tokens.size())bad(t.begin,"unclosed map");n.end=tokens[cursor++].end;}
        else if(t.kind==Token::Colon || t.kind==Token::Rows)n=layout(t);
        // A count measures values, not tokens. The first value may itself
        // be a prefix expression. Preserve only explicit call/constructor
        // heads and the documented leading CPU bits tag as scalar heads.
        else if(t.kind==Token::Count){n.kind=Node::List;n.begin=t.begin;for(uint64_t j=0;j<t.count;++j)n.items.push_back(value(j==0));n.end=t.count?n.items.back().end:t.end;if(body && !n.items.empty() && n.items[0].kind==Node::String && imports.count(n.items[0].text)){if(n.items.size()!=imports.at(n.items[0].text)+1)bad(t.begin,"explicit imported call width mismatch");used.insert(n.items[0].text);}}
        else if(t.kind==Token::Atom){n=t.value;if(!t.quoted && profile=='g' && n.kind==Node::String && (n.text=="zero" || n.text=="one"))n.text=n.text=="zero"?"f0":"f1";if(!t.quoted && n.kind==Node::String && (!data_head || operation(n.text).second>=0 || n.text=="fn" || ((profile=='k' || profile=='c') && n.text.find('.')!=std::string::npos) || (profile=='g' && (n.text=="vec2" || n.text=="vec3" || n.text=="vec4")))){
                if(n.text=="fn"){--cursor;n=function();}
                else{auto op=operation(n.text);auto f=functions.find(n.text),i=imports.find(n.text);int count=op.second;if(count<0 && f!=functions.end())count=static_cast<int>(f->second);if(count<0 && i!=imports.end()){count=static_cast<int>(i->second);if(body)used.insert(i->first);}
                    if(count>=0){Node expression;expression.kind=Node::List;expression.begin=t.begin;Node head=n;if(op.second>=0)head.text=op.first;expression.items.push_back(head);for(int j=0;j<count;++j){bool continuation=cursor<tokens.size() && cursor && tokens[cursor-1].line>t.line && tokens[cursor].indent==t.indent && (tokens[cursor].kind==Token::Colon || tokens[cursor].kind==Token::Rows || tokens[cursor].kind==Token::Count);if(cursor==tokens.size() || (tokens[cursor].line!=t.line && !continuation))bad(t.begin,"prefix operand missing before line end");expression.items.push_back(value(false));}expression.end=tokens[cursor-1].end;n=std::move(expression);}
                    else if(((profile=='k' || profile=='c') && n.text=="bits") || (profile=='g' && (n.text=="vec2" || n.text=="vec3" || n.text=="vec4"))){Node expression;expression.kind=Node::List;expression.begin=t.begin;if(profile=='g')n.text="f"+n.text.substr(3);expression.items.push_back(n);while(cursor<tokens.size() && tokens[cursor].line==t.line && tokens[cursor].kind!=Token::Semicolon && tokens[cursor].kind!=Token::Close)expression.items.push_back(value(false));if(expression.items.size()<2 || expression.items.size()>33)bad(t.begin,"final variadic constructor requires1..32 expressions");expression.end=tokens[cursor-1].end;n=std::move(expression);}
                    else if((profile=='k' || profile=='c') && n.text.find('.')!=std::string::npos){auto dot=n.text.find('.');if(n.text.find('.',dot+1)==std::string::npos){std::string buffer=n.text.substr(0,dot),index=n.text.substr(dot+1);if(identifier(buffer) && (identifier(index) || decimal(index))){Node expression;expression.kind=Node::List;expression.begin=t.begin;expression.end=t.end;Node get=n;get.text="get";Node base=n;base.text=buffer;Node position=scalar(index,t.begin+dot+1);expression.items={get,base,position};n=std::move(expression);}}}
                }
            }}else bad(t.begin,"unexpected delimiter where value required");
        --depth;return n;
    }
public:
    explicit Revision2Reader(std::string bytes):source(std::move(bytes)){}
    Revision2 read() {
        lex();if(profile=='k' && cursor<tokens.size() && tokens[cursor].kind==Token::Atom && tokens[cursor].value.text=="uses"){
            ++cursor;while(cursor<tokens.size() && tokens[cursor].kind==Token::Atom){auto token=tokens[cursor++];auto spelling=string(token.value,0);size_t colon=spelling.find(':');if(colon==std::string::npos || !identifier(spelling.substr(0,colon)) || !decimal(spelling.substr(colon+1)))bad(token.begin,"expected name:arity signature");std::string id=spelling.substr(0,colon),number=spelling.substr(colon+1);if(number.size()>2)bad(token.begin,"signature exceeds64 arguments");size_t count=0;for(char c:number)count=count*10+c-'0';if(count>64 || operation(id).second>=0 || id=="bits" || !imports.emplace(id,count).second)bad(token.begin,"reserved, duplicate or oversized signature");}
        }
        Node root=value(false);if(cursor!=tokens.size())bad(tokens[cursor].begin,"expected one complete source value");for(const auto& item:imports)if(!used.count(item.first))bad(0,"unused imported syntax width");
        size_t values=0;std::function<void(const Node&,unsigned)> bounded=[&](const Node& n,unsigned open){if(++values>250000)bad(n.begin,"normalized revision2 values exceed250000");if(n.kind==Node::List || n.kind==Node::Record){if(++open>128)unsupported(0,n.begin,"normalized revision2 nesting exceeds128");for(const auto& child:n.items)bounded(child,open);}};bounded(root,0);
        return {profile,std::move(root),std::move(imports),std::move(function_forms)};
    }
};
} // namespace recovery
