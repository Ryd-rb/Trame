// Original landscape. Fixed geometry keeps comparisons stable while the Trame color changes.
function landscape(canvas) {
  const ctx=canvas.getContext("2d",{alpha:false});
  if (!ctx) throw Error("Canvas 2D is unavailable.");
  const w=canvas.width, h=canvas.height, horizon=810, sun=858;
  const mix=(a,b,t)=>a.map((v,i)=>Math.round(v+(b[i]-v)*t));
  const css=c=>"rgb("+c.join(",")+")";
  function gradient(y,end,stops) {
    const g=ctx.createLinearGradient(0,y,0,end);
    for(const [p,c] of stops)g.addColorStop(p,css(c));
    return g;
  }
  let seed=501;
  function random(){seed=(Math.imul(seed,1664525)+1013904223)>>>0;return seed/4294967296}
  const noise=document.createElement("canvas");
  noise.width=420;noise.height=420;
  const n=noise.getContext("2d"), image=n.createImageData(420,420);
  for(let i=0;i<image.data.length;i+=4){
    const value=random()*255;
    image.data[i]=image.data[i+1]=image.data[i+2]=value; image.data[i+3]=255;
  }
  n.putImageData(image,0,0);
  const texture=ctx.createPattern(noise,"repeat");
  function ridge(points,roughness,forest=0){
    const profile=new Float32Array(w+1);
    function segment(x0,y0,x1,y1,a){
      if(x1-x0<=1){profile[x0]=y0;profile[x1]=y1;return}
      const mid=(x0+x1)>>1, y=(y0+y1)/2+(random()-.5)*a;
      segment(x0,y0,mid,y,a*.61);segment(mid,y,x1,y1,a*.61);
    }
    for(let i=1;i<points.length;i++){
      const [x0,y0]=points[i-1],[x1,y1]=points[i];
      segment(x0,y0,x1,y1,roughness);
    }
    const p=new Path2D();
    p.moveTo(0,horizon);
    for(let x=0;x<=w;x++)p.lineTo(x,profile[x]);
    p.lineTo(w,horizon);p.closePath();
    if(forest){
      for(let x=0;x<=w;x+=2+Math.floor(random()*4)){
        const y=profile[x]+7,t=forest*(.18+random()**2)*Math.min(1,(horizon-y)/80);
        if(t<=0)continue;
        p.moveTo(x,y-t);
        for(let i=1;i<=5;i++){
          p.lineTo(x+t*.032*i,y-t+t*i/5);
          p.lineTo(x+t*.012*i,y-t+t*i/5);
        }
        p.lineTo(x-t*.14,y);
        for(let i=4;i>0;i--){
          p.lineTo(x-t*.012*i,y-t+t*i/5);
          p.lineTo(x-t*.032*i,y-t+t*i/5);
        }
        p.closePath();
      }
    }
    return p;
  }
  const layers=[
    ridge([[0,448],[142,495],[345,411],[564,548],[630,536],[761,601],[962,513],[1037,536],[1258,386],[1440,468]],66),
    ridge([[0,373],[180,470],[262,483],[443,589],[542,568],[760,675],[891,668],[1120,560],[1200,575],[1440,470]],42),
    ridge([[0,506],[200,558],[420,680],[525,651],[780,747],[966,699],[1099,615],[1194,614],[1440,490]],32,7),
    ridge([[0,563],[130,599],[337,696],[489,701],[749,787],[864,784],[1055,731],[1252,639],[1440,606]],23,16),
    ridge([[0,635],[144,673],[256,741],[484,780],[670,810],[933,810],[1148,748],[1266,735],[1440,663]],16,31),
    ridge([[0,686],[87,705],[202,776],[350,810],[1160,810],[1326,781],[1440,712]],10,64)
  ];
  const ripples=Array.from({length:3600},()=>[random()*w,horizon+random()*(h-horizon),random(),random()]);
  const glints=Array.from({length:320},()=>[random()-.5,random()**2,random()]);
  const birds=new Path2D();
  for(const [x,y,t] of [[420,351,1.05],[462,326,.72],[506,345,.47],[377,332,.52],[497,294,.4]]){
    birds.moveTo(x-22*t,y-11*t);
    birds.quadraticCurveTo(x-5*t,y-8*t,x,y);
    birds.quadraticCurveTo(x+7*t,y-16*t,x+24*t,y-16*t);
    birds.quadraticCurveTo(x+9*t,y-13*t,x,y+5*t);
    birds.quadraticCurveTo(x-12*t,y-7*t,x-22*t,y-11*t);
    birds.closePath();
  }
  const mirrored=document.createElement("canvas");mirrored.width=w;mirrored.height=horizon;
  const copy=mirrored.getContext("2d");
  return function paint(color){
    const deep=mix([7,12,34],color,.20), peach=[255,196,150], warm=[255,235,185], white=[255,250,224];
    const sky=mix(color,[25,37,97],.22), haze=mix(color,[255,212,191],.74);
    ctx.fillStyle=gradient(0,horizon,[[0,sky],[.34,mix(color,[250,224,247],.52)],[.61,haze],[.83,peach],[1,warm]]);
    ctx.fillRect(0,0,w,horizon);
    const glow=ctx.createRadialGradient(sun,465,108,sun,465,445);
    glow.addColorStop(0,"#ffdfae85");glow.addColorStop(1,"#ffccb200");
    ctx.fillStyle=glow;ctx.fillRect(0,0,w,horizon);
    ctx.fillStyle=gradient(312,610,[[0,white],[1,warm]]);
    ctx.beginPath();ctx.arc(sun,460,148,0,2*Math.PI);ctx.fill();
    const palette=[mix(color,haze,.76),mix(color,haze,.53),mix(color,haze,.19),mix(color,deep,.19),mix(color,deep,.58),deep];
    for(const [i,p] of layers.entries()){
      const c=palette[i];
      ctx.fillStyle=gradient(375+49*i,horizon,[[0,c],[1,mix(c,haze,i<3?.32:.04)]]);
      ctx.fill(p);
    }
    ctx.fillStyle=deep;ctx.fill(birds);
    ctx.fillStyle=gradient(horizon,h,[[0,mix(haze,warm,.6)],[.45,mix(haze,color,.45)],[1,mix(deep,color,.68)]]);
    ctx.fillRect(0,horizon,w,h-horizon);
    copy.drawImage(canvas,0,0);
    ctx.save();ctx.translate(0,horizon*2);ctx.scale(1,-1);
    for(let y=0;y<h-horizon;y+=3){
      const offset=Math.sin(y*42.4)*(y/27+3);
      ctx.globalAlpha=.76-y*.0016;
      ctx.drawImage(mirrored,0,horizon-y-3,w,3,-20+offset,horizon-y-3,w+40,3);
    }
    ctx.restore();
    for(const [x,y,a,b] of ripples){
      const s=(y-horizon)/390;
      ctx.fillStyle=a<.53?"#ffffff33":"#12123822";
      ctx.fillRect(x,y,b*b*(14+95*s),.8+s*1.6);
    }
    ctx.fillStyle=css(white);
    for(const [a,s,b] of glints){
      ctx.globalAlpha=(1-s)*.82;
      ctx.fillRect(sun+a*(65+280*s)-8,horizon+s*380,4+35*b,1+3*b);
    }
    ctx.globalAlpha=.10;ctx.fillStyle=texture;ctx.fillRect(0,0,w,h);ctx.globalAlpha=1;
  };
}
