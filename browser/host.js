// Browser demonstration adapter. The Trame program supplies every displayed RGB value.
const $=id=>document.getElementById(id);
const show=(id,text)=>{ $(id).textContent=text; $(id).hidden=!text; };
const hex=(n,width)=>n.toString(16).toUpperCase().padStart(width,"0");
const element=(tag,className,value)=>{
  const item=document.createElement(tag);
  item.className=className;
  if(value!==undefined)item.textContent=value;
  return item;
};
function openApp(run){
  let state, selected, painted, pending=0, revision=0;
  const draw=landscape($("art"));
  const names=["Red","Green","Blue"], max=[31,63,31], shift=[11,5,0];
  const colors=[["#de4752","#af2c42","#f8dee1"],["#21945b","#197045","#d9eee3"],["#3866dc","#3058bf","#dee6fa"]];
  function unpack(k){
    if(!Number.isInteger(k)||k<0||k>65535)throw Error("Invalid 16-bit input.");
    const [r,g,b,ticks]=run(k);
    if(![r,g,b].every(v=>Number.isInteger(v)&&v>=0&&v<=255)||ticks!==16)
      throw Error("Unexpected RGB565 module result.");
    return {rgb:[r,g,b],ticks,hex:"#"+hex(r,2)+hex(g,2)+hex(b,2)};
  }
  const presets=settings.presets.map(([name,value])=>{
    const button=element("button","preset"), k=parseInt(value,16);
    button.style.background=unpack(k).hex;
    button.title=name;
    button.setAttribute("aria-label",name);
    button.onclick=()=>update(k);
    $("presets").append(button);
    return {button,k};
  });
  const channels=names.map((name,i)=>{
    const row=element("div","channel"),top=element("div","row"),label=element("label","label");
    const dot=element("span","dot"),value=element("span","value"),number=element("b","number");
    const slider=element("input","slider");
    slider.id="ch"+i;
    slider.type="range";slider.min="0";slider.max=String(max[i]);slider.step="1";
    label.htmlFor=slider.id;
    dot.style.setProperty("--hue",colors[i][0]);
    label.append(dot,name);value.append(number," / "+max[i]);top.append(label,value);
    row.append(top,slider);$("channels").append(row);
    const mask=max[i]<<shift[i];
    slider.oninput=()=>update((state&~mask)|(slider.valueAsNumber<<shift[i]));
    const cells=element("div","group");
    cells.style.setProperty("--ink",colors[i][1]);cells.style.setProperty("--pale",colors[i][2]);
    $("bits").append(cells);
    for(let b=shift[i]+(i===1?5:4);b>=shift[i];b--){
      const button=element("button","bit");
      button.title=name+" · bit "+b;
      button.setAttribute("aria-label",name+" bit "+b);
      button.id="bit"+b;
      button.onclick=()=>update(state^(1<<b));
      cells.append(button);
    }
    return {slider,number,mask};
  });
  function paint(){
    pending=0;
    if(painted!==state){draw(selected.rgb);painted=state}
  }
  function update(k){
    selected=unpack(k);state=k;revision++;
    show("notice","");
    $("word").removeAttribute("aria-invalid");
    $("word").value=hex(k,4);
    $("hex").textContent=selected.hex;
    $("rgb").textContent="rgb("+selected.rgb.join(", ")+")";
    $("chip").style.background=selected.hex;
    $("detail").textContent="rgb565.trame · "+selected.ticks+" logical ticks";
    for(const {button,k:key} of presets)button.setAttribute("aria-pressed",String(key===k));
    for(const [i,{slider,number,mask}] of channels.entries()){
      const value=(k&mask)>>>shift[i];
      slider.value=String(value);number.textContent=value;
      slider.style.setProperty("--ramp","linear-gradient(90deg, "+unpack(k&~mask).hex+", "+unpack(k|mask).hex+")");
      slider.style.setProperty("--sample",selected.hex);
    }
    for(let i=0;i<16;i++){
      const bit=(k>>i)&1, button=$("bit"+i);
      button.textContent=String(bit);button.setAttribute("aria-pressed",String(!!bit));
    }
    if(!pending)pending=requestAnimationFrame(paint);
  }
  function submitWord(){
    const text=$("word").value.trim();
    if(/^[0-9a-f]{4}$/i.test(text))update(parseInt(text,16));
    else{
      $("word").setAttribute("aria-invalid","true");
      show("notice","Use four hexadecimal digits (0–9, A–F). Escape restores the current color.");
    }
  }
  $("word").onchange=submitWord;
  $("word").onfocus=()=>$("word").select();
  $("word").onkeydown=e=>{
    if(e.key==="Enter")submitWord();
    if(e.key==="Escape")update(state);
  };
  $("shuffle").onclick=()=>update((state+1+Math.floor(Math.random()*65535))%65536);
  $("copy").onclick=async()=>{
    const rev=revision, color=selected.hex;
    try{
      await navigator.clipboard.writeText(color);
      if(rev===revision)show("notice","Copied "+color+".");
    }catch{
      if(rev!==revision)return;
      const selection=getSelection();
      if(selection)selection.selectAllChildren($("hex"));
      show("notice","Copy the selected color with Ctrl+C or ⌘C.");
    }
  };
  $("save").onclick=()=>{
    if(pending)cancelAnimationFrame(pending);
    paint();
    try{
      const a=document.createElement("a");
      a.download="colorfield-"+hex(state,4)+".png";
      a.href=$("art").toDataURL("image/png");
      if(!a.href.startsWith("data:image/png;"))throw Error("Image encoding failed");
      a.click();
    }catch{show("notice","PNG export failed. Save the canvas image directly.")}
  };
  update(parseInt(settings.initial,16));
  $("save").disabled=false;
  $("app").hidden=false;
  $("stats").hidden=false;
  show("error","");
}
try{
  const module=new WebAssembly.Module(bytes);
  if(WebAssembly.Module.imports(module).length!==0)throw Error("Unexpected module dependency.");
  openApp(new WebAssembly.Instance(module).exports.run);
}catch{
  show("error","This preview needs WebAssembly with multi-value results, Canvas 2D and an intact local file.");
}
