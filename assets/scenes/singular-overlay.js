(function(){
"use strict";
const PAGES=["landing","lab","playbooks","governance","verified-profile"];
const LABELS={landing:"Landing",lab:"Lab",playbooks:"Playbooks",governance:"Governance","verified-profile":"Verified Profile"};
const FLAVORS={
 "thundercloud-wheat":["wheat-seed","poppy","lark-feather","cloud-curl","grasshopper-arc"],
 "lava-snow":["ember","steam-curl","snow-crystal","raven-feather","crust-spark"],
 "desert-snow":["sand-grains","dune-ripple","snow-crystal","lark-feather","beetle-dot"]
};
const reduced=window.matchMedia&&window.matchMedia("(prefers-reduced-motion: reduce)").matches;
const clamp=(v,a,b)=>Math.max(a,Math.min(b,v));
const rand=(a,b)=>a+Math.random()*(b-a); // fix 2026-12-29: pack v5 used rand() in SceneAudio but never defined it
const lerp=(a,b,t)=>a+(b-a)*t;
const smooth=t=>{t=clamp(t,0,1);return t*t*(3-2*t)};
const easeOut=t=>1-Math.pow(1-clamp(t,0,1),3);
function mulberry32(seed){return function(){seed|=0;seed=seed+0x6D2B79F5|0;let t=Math.imul(seed^seed>>>15,1|seed);t=t+Math.imul(t^t>>>7,61|t)^t;return((t^t>>>14)>>>0)/4294967296}}
function keyframes(t,points,values){
 if(t<=points[0])return values[0];
 for(let i=1;i<points.length;i++){if(t<=points[i]){const u=(t-points[i-1])/(points[i]-points[i-1]);return lerp(values[i-1],values[i],smooth(u))}}
 return values[values.length-1];
}
function cubic(p0,p1,p2,p3,t){const u=1-t;return{x:u*u*u*p0.x+3*u*u*t*p1.x+3*u*t*t*p2.x+t*t*t*p3.x,y:u*u*u*p0.y+3*u*u*t*p1.y+3*u*t*t*p2.y+t*t*t*p3.y}}
const scrollState={y:window.scrollY||0,velocity:0,progress:0,last:performance.now()};
function updateScroll(){
 const now=performance.now(),y=window.scrollY||document.documentElement.scrollTop||0;
 const dt=Math.max(16,now-scrollState.last)/1000;
 scrollState.velocity=clamp((y-scrollState.y)/dt,-2400,2400);
 scrollState.y=y;scrollState.last=now;
 const max=Math.max(1,document.documentElement.scrollHeight-window.innerHeight);
 scrollState.progress=clamp(y/max,0,1);
}
window.addEventListener("scroll",updateScroll,{passive:true});updateScroll();

function glyphMarkup(page){
 if(page==="landing")return `<g class="glyph-core"><circle class="field-b disc" r="23"/><circle class="glyph-line" r="17"/><g class="part-head"><circle class="field-a" cy="-6" r="6"/></g><g class="part-shoulders"><path class="field-a" d="M-10 15c2-8 18-8 20 0z"/></g><g class="part-orbit"><circle class="accent-fill" cx="17" cy="0" r="3.4"/></g></g>`;
 if(page==="lab")return `<g class="glyph-core"><circle class="field-b disc" r="23"/><path class="field-a" d="M0-18 17 14H-17z"/><path class="field-b" d="M0-3 8 14H-8z"/><path class="highlight h1" d="M0-18 8 2H-8z"/><path class="highlight h2" d="M-17 14-8 2 0 14z"/><path class="highlight h3" d="M17 14 8 2 0 14z"/><g class="part-orbit"><circle class="accent-fill" cx="0" cy="-19" r="3.2"/></g></g>`;
 if(page==="playbooks")return `<g class="glyph-core"><circle class="field-b disc" r="23"/><g class="part-sun"><circle class="accent-fill" cy="-7" r="7"/></g><g class="part-horizon"><path class="field-a" d="M-19 13c8-7 30-7 38 0v6H-19z"/></g><circle class="field-b part-dot d1" cx="-10" cy="13" r="2.4"/><circle class="field-b part-dot d2" cx="0" cy="11" r="2.4"/><circle class="field-b part-dot d3" cx="10" cy="13" r="2.4"/></g>`;
 if(page==="governance")return `<g class="glyph-core"><circle class="field-b disc" r="23"/><circle class="glyph-line thick" r="16"/><g class="part-loop"><path class="glyph-line thick" d="M-12 8c8-18 24-18 24 0 0 12-24 12-24 0z"/></g><g class="part-body"><circle class="field-a" cy="7" r="4.5"/></g><g class="part-orbit"><circle class="accent-fill" cx="16" cy="0" r="3.4"/></g></g>`;
 return `<g class="glyph-core"><circle class="field-b disc" r="23"/><g class="part-wing-left"><path class="field-a" d="M-3-4C-14-16-22-12-21-3c7 1 13 4 18 9z"/></g><g class="part-wing-right"><path class="field-a" d="M3-4C14-16 22-12 21-3c-7 1-13 4-18 9z"/></g><path class="field-a" d="M0-12c5 6 5 17 0 25-5-8-5-19 0-25z"/><g class="part-badge"><circle class="accent-fill" cx="11" cy="12" r="7"/><path class="check" d="m7.5 12 2.4 2.4 4.8-5"/></g></g>`;
}
function flavorMarkup(flavor){
 const map={
  "wheat-seed":`<path class="flavor-line" d="M0 10C1 2 3-5 8-12M2 0l-8-6M3-4l8-7M5-8l-5-8"/>`,
  "poppy":`<circle class="pop-fill" r="5"/><circle class="field-b" r="1.8"/>`,
  "lark-feather":`<path class="flavor-shape" d="M-12 8C-4-8 8-14 14-12 12 2 2 10-12 8z"/><path class="flavor-line" d="M-11 8C-2 1 6-5 13-11"/>`,
  "cloud-curl":`<path class="flavor-line thick" d="M-13 5c-6-8 4-16 10-10 3-7 15-5 15 3 7 2 5 12-3 12H-8c-5 0-7-3-5-5z"/>`,
  "grasshopper-arc":`<path class="flavor-line" d="M-13 8Q0-16 14 7"/><circle class="accent-fill" cx="14" cy="7" r="2.6"/>`,
  "ember":`<circle class="accent-fill" r="4.6"/><circle class="pop-fill" cx="7" cy="-7" r="2.2"/><circle class="accent-fill" cx="-7" cy="6" r="1.8"/>`,
  "steam-curl":`<path class="flavor-line thick" d="M-5 13c-8-8 7-12 0-22M7 13c-8-8 7-12 0-22"/>`,
  "snow-crystal":`<path class="flavor-line" d="M0-13V13M-11-7 11 7M11-7-11 7M0-13l-4 5M0-13l4 5M0 13l-4-5M0 13l4-5"/>`,
  "raven-feather":`<path class="ink-shape" d="M-13 10C-6-9 7-16 15-14 13 3 1 12-13 10z"/><path class="flavor-line" d="M-12 10C-2 2 7-6 14-13"/>`,
  "crust-spark":`<path class="flavor-line thick" d="M-13 7-4-2 2 5 13-9M-4-2l-2-9M2 5l8 6"/>`,
  "sand-grains":`<circle class="accent-fill" cx="-8" cy="4" r="2.4"/><circle class="pop-fill" cx="0" cy="-4" r="3"/><circle class="accent-fill" cx="9" cy="5" r="2"/><circle class="field-a" cx="5" cy="-11" r="1.7"/>`,
  "dune-ripple":`<path class="flavor-line thick" d="M-15 6C-6-4 5 12 15 0M-15 12C-5 3 6 17 15 7"/>`,
  "beetle-dot":`<ellipse class="ink-shape" rx="8" ry="6"/><path class="flavor-line" d="M-6-4-14-10M6-4l8-6M-7 4l-9 3M7 4l9 3"/>`
 };
 return `<g class="flavor-accent">${map[flavor]||map["sand-grains"]}</g>`;
}

class SingularScene{
 constructor(svg){
  this.svg=svg;this.kind=svg.getAttribute("data-scene")||"thundercloud-wheat";
  this.layer=svg.querySelector(".singular-layer");
  this.vb=(svg.getAttribute("viewBox")||"0 0 1000 625").split(/\s+/).map(Number);
  this.active=[];this.recent=[];this.pointer={x:.5,y:.5,vx:0,vy:0,speed:0,inside:false,last:0};
  this.audio=null;this.enabled=false;this.volume=.8;this.ambientTimer=null;this.seedBase=Math.floor(Math.random()*1e9);
  this.bind();this.loop=this.loop.bind(this);requestAnimationFrame(this.loop);
  if(!reduced)this.scheduleAmbient(900);
 }
 bind(){
  const pos=e=>{const r=this.svg.getBoundingClientRect();return{x:clamp((e.clientX-r.left)/Math.max(1,r.width),0,1),y:clamp((e.clientY-r.top)/Math.max(1,r.height),0,1)}};
  this.svg.addEventListener("pointermove",e=>{
   const p=pos(e),now=performance.now(),dt=Math.max(16,now-(this.pointer.last||now))/1000;
   this.pointer.vx=clamp((p.x-this.pointer.x)/dt,-3,3);this.pointer.vy=clamp((p.y-this.pointer.y)/dt,-3,3);
   this.pointer.speed=Math.hypot(this.pointer.vx,this.pointer.vy);
   this.pointer.x=p.x;this.pointer.y=p.y;this.pointer.inside=true;this.pointer.last=now;
   if(this.audio)this.audio.pointer(this.pointer);
  });
  this.svg.addEventListener("pointerleave",()=>{this.pointer.inside=false;this.pointer.speed=0;if(this.audio)this.audio.pointer(this.pointer)});
  this.svg.addEventListener("pointerdown",e=>{
   const p=pos(e);this.pointer.x=p.x;this.pointer.y=p.y;
   this.toggleAudio(true);
   this.spawn({source:"click",at:p});
   if(this.audio)this.audio.touch(p,this.pointer.speed);
  });
  this.svg.addEventListener("wheel",e=>{
   scrollState.velocity=clamp(scrollState.velocity+e.deltaY*2.2,-2400,2400);
  },{passive:true});
  this.svg.addEventListener("keydown",e=>{
   if(e.key>="1"&&e.key<="5")this.spawn({source:"key",at:{x:.5,y:.46},page:PAGES[Number(e.key)-1]});
   if(e.key===" "){e.preventDefault();this.toggleAudio()}
  });
  document.addEventListener("visibilitychange",()=>{
   if(!this.audio)return;
   if(document.hidden)this.audio.suspend();else if(this.enabled)this.audio.resume();
  });
 }
 scheduleAmbient(delay){
  clearTimeout(this.ambientTimer);
  this.ambientTimer=setTimeout(()=>{
   if(!document.hidden&&this.active.length===0)this.spawn({source:"ambient"});
   this.scheduleAmbient(3600+Math.random()*4600);
  },delay);
 }
 choosePlan(options){
  options=options||{};
  for(let attempt=0;attempt<40;attempt++){
   const seed=(this.seedBase+Math.floor(Math.random()*1e9)+attempt*7919)>>>0;
   const rng=mulberry32(seed);
   const page=options.page||PAGES[Math.floor(rng()*PAGES.length)];
   const flavors=FLAVORS[this.kind]||FLAVORS["thundercloud-wheat"];
   const flavor=flavors[Math.floor(rng()*flavors.length)];
   const accents=["ring","orbit","highlight","trail"];
   for(let i=accents.length-1;i>0;i--){const j=Math.floor(rng()*(i+1));[accents[i],accents[j]]=[accents[j],accents[i]]}
   const start=options.at?{x:options.at.x,y:options.at.y}:this.randomAnchor(rng);
   let end=this.randomAnchor(rng);
   let guard=0;
   while(Math.hypot(end.x-start.x,end.y-start.y)<.34&&guard++<24)end=this.randomAnchor(rng);
   const signature=[page,flavor,accents.join("-"),Math.floor(start.x*3),Math.floor(start.y*3),Math.floor(end.x*3),Math.floor(end.y*3)].join("|");
   const duplicate=this.active.some(a=>a.signature===signature)||this.recent.includes(signature);
   if(duplicate&&attempt<39)continue;
   const wind=this.environmentVector();
   const mid={x:(start.x+end.x)/2,y:(start.y+end.y)/2};
   const dx=end.x-start.x,dy=end.y-start.y,len=Math.max(.001,Math.hypot(dx,dy));
   const normal={x:-dy/len,y:dx/len},bend=(rng()*.34-.17);
   const c1={x:lerp(start.x,end.x,.28)+normal.x*bend+wind.x*.035,y:lerp(start.y,end.y,.28)+normal.y*bend+wind.y*.035};
   const c2={x:lerp(start.x,end.x,.72)-normal.x*bend*.72+wind.x*.05,y:lerp(start.y,end.y,.72)-normal.y*bend*.72+wind.y*.05};
   return{seed,rng,page,flavor,accents,signature,start,end,c1,c2,
    duration:3*(0.88+rng()*.5),
    boundaries:[0,.10+rng()*.04,.28+rng()*.06,.60+rng()*.08,.80+rng()*.06,1],
    phase:rng()*Math.PI*2,orbitRadius:3+rng()*7,orbitSquash:.42+rng()*.34,
    baseScale:.17+rng()*.13,baseRotation:-14+rng()*28,depth:.45+rng()*.8,
    attract:rng()<.58?1:-1,source:options.source||"ambient"};
  }
 }
 randomAnchor(rng){
  const zones=[
   ()=>({x:.04+rng()*.12,y:.12+rng()*.76}),
   ()=>({x:.84+rng()*.12,y:.12+rng()*.76}),
   ()=>({x:.12+rng()*.76,y:.05+rng()*.14}),
   ()=>({x:.12+rng()*.76,y:.81+rng()*.14}),
   ()=>({x:.18+rng()*.64,y:.18+rng()*.64})
  ];
  return zones[Math.floor(rng()*zones.length)]();
 }
 environmentVector(){
  if(this.kind==="lava-snow")return{x:-.28,y:-.72};
  if(this.kind==="desert-snow")return{x:.82,y:.16};
  return{x:.72,y:-.18};
 }
 spawn(options){
  if(!this.layer)return null;
  if(this.active.length>=2)return null;
  const plan=this.choosePlan(options||{});
  const ns="http://www.w3.org/2000/svg";
  const group=document.createElementNS(ns,"g");
  group.setAttribute("class","singular-animation");
  group.setAttribute("data-page",plan.page);group.setAttribute("data-flavor",plan.flavor);
  group.setAttribute("data-signature",plan.signature);group.setAttribute("opacity","0");
  group.innerHTML=`<path class="singular-trail" d=""/><circle class="phase-ring" r="30"/>${glyphMarkup(plan.page)}${flavorMarkup(plan.flavor)}`;
  this.layer.appendChild(group);
  const anim={...plan,el:group,age:0,trail:[],flourishPlayed:false,resolvePlayed:false,
   ring:group.querySelector(".phase-ring"),trailEl:group.querySelector(".singular-trail"),
   flavorEl:group.querySelector(".flavor-accent"),core:group.querySelector(".glyph-core")};
  this.active.push(anim);
  this.recent.push(plan.signature);if(this.recent.length>7)this.recent.shift();
  this.svg.dispatchEvent(new CustomEvent("ah-singular",{detail:{scene:this.kind,page:plan.page,label:LABELS[plan.page],flavor:plan.flavor,source:plan.source,signature:plan.signature},bubbles:true}));
  return anim;
 }
 phaseName(t,b){
  if(t<b[1])return"seed";if(t<b[2])return"emerge";if(t<b[3])return"travel";if(t<b[4])return"flourish";return"resolve";
 }
 loop(now){
  const dt=Math.min(.05,(now-(this.prev||now))/1000);this.prev=now;
  scrollState.velocity*=Math.pow(.12,dt);
  const gust=.5+.34*Math.sin(now/1900)+.16*Math.sin(now/613);
  this.svg.style.setProperty("--gust",gust.toFixed(3));
  this.svg.style.setProperty("--scroll-progress",scrollState.progress.toFixed(3));
  if(this.audio&&this.enabled)this.audio.frame(gust,this.pointer);
  this.active=this.active.filter(a=>this.update(a,dt,now,gust));
  requestAnimationFrame(this.loop);
 }
 update(a,dt,now,gust){
  const scrollBoost=clamp(Math.abs(scrollState.velocity)/1800,0,.18);
  a.age+=dt*(reduced?1.8:(0.96+scrollBoost));
  const t=clamp(a.age/a.duration,0,1),b=a.boundaries;
  if(t>=1){a.el.remove();return false}
  const w=this.vb[2],h=this.vb[3];
  const pathT=smooth(keyframes(t,[0,b[1],b[2],b[3],b[4],1],[0,.03,.18,.72,.94,1]));
  let p=cubic(a.start,a.c1,a.c2,a.end,pathT);
  const wind=this.environmentVector();
  p.x+=wind.x*gust*.012*Math.sin(t*Math.PI);
  p.y+=wind.y*gust*.010*Math.sin(t*Math.PI);
  if(this.pointer.inside){
   const dx=this.pointer.x-p.x,dy=this.pointer.y-p.y,dist=Math.max(.035,Math.hypot(dx,dy));
   const pull=a.attract*clamp(.16-dist,0,.16)*.34;
   p.x+=dx/dist*pull+this.pointer.vx*.006;
   p.y+=dy/dist*pull+this.pointer.vy*.006;
  }
  p.y+=clamp(scrollState.velocity/2400,-1,1)*.028*a.depth;
  p.x+=Math.sin(scrollState.progress*Math.PI*2+a.phase)*.006*a.depth;
  const orbitAngle=Math.PI*2*t+a.phase;
  const ox=Math.cos(orbitAngle)*a.orbitRadius,oy=Math.sin(orbitAngle)*a.orbitRadius*a.orbitSquash;
  const x=p.x*w+ox,y=p.y*h+oy;
  const phase=this.phaseName(t,b);
  a.el.setAttribute("data-phase",phase);
  const scale=a.baseScale*keyframes(t,[0,b[1],b[2],b[3],b[4],1],[.32,1.08,.96,1.04,1.10,.42]);
  const breathe=.96+.07*Math.sin(Math.PI*2*t+a.phase);
  const opacity=keyframes(t,[0,b[1],b[4],1],[0,1,1,0]);
  const rotation=a.baseRotation+Math.sin(Math.PI*t)*(a.page==="verified-profile"?10:a.page==="governance"?8:6);
  a.el.setAttribute("transform",`translate(${x.toFixed(1)} ${y.toFixed(1)}) rotate(${rotation.toFixed(1)}) scale(${(scale*breathe).toFixed(3)})`);
  a.el.setAttribute("opacity",opacity.toFixed(3));
  this.updateParts(a,t);
  this.updateAccents(a,t,x,y);
  if(this.audio&&this.enabled&&!a.flourishPlayed&&t>=b[3]){a.flourishPlayed=true;this.audio.pop(a.page,p.x)}
  if(this.audio&&this.enabled&&!a.resolvePlayed&&t>=b[4]){a.resolvePlayed=true;if(Math.random()<.42)this.audio.animal((p.x-.5)*1.3)}
  return true;
 }
 updateParts(a,t){
  const q=s=>a.el.querySelector(s);
  const orbit=q(".part-orbit");
  if(orbit){const angle=360*t;orbit.setAttribute("transform",`rotate(${angle.toFixed(1)})`)}
  if(a.page==="landing"){
   const s=keyframes(t,[0,.33,.67,1],[.70,1.05,1,.70]);
   const head=q(".part-head"),shoulders=q(".part-shoulders");
   if(head)head.setAttribute("transform",`translate(0 ${(-6*(s-1)).toFixed(2)}) scale(${s.toFixed(3)})`);
   if(shoulders)shoulders.setAttribute("transform",`scale(${keyframes(t,[0,.33,.67,1],[.80,1.05,1,.80]).toFixed(3)})`);
  }
  if(a.page==="lab"){
   [".h1",".h2",".h3"].forEach((sel,i)=>{
    const el=q(sel);if(!el)return;
    const start=[0,.33,.61][i],peak=start+.11,end=[.42,.76,1][i];
    el.setAttribute("opacity",keyframes(t,[start,peak,end],[0,.85,0]).toFixed(3));
   });
  }
  if(a.page==="playbooks"){
   const sun=q(".part-sun"),horizon=q(".part-horizon");
   if(sun)sun.setAttribute("transform",`translate(0 ${(-12*Math.sin(Math.PI*t)).toFixed(2)}) scale(${(0.94+.12*Math.sin(Math.PI*t)).toFixed(3)})`);
   if(horizon)horizon.setAttribute("transform",`translate(0 ${(5*Math.sin(Math.PI*t)).toFixed(2)})`);
   [".d1",".d2",".d3"].forEach((sel,i)=>{const el=q(sel);if(el)el.setAttribute("transform",`translate(0 ${(-8*Math.sin(Math.PI*clamp(t*1.15-i*.08,0,1))).toFixed(2)})`)});
  }
  if(a.page==="governance"){
   const loop=q(".part-loop"),body=q(".part-body");
   if(loop)loop.setAttribute("transform",`rotate(${(-8+16*Math.sin(Math.PI*t)).toFixed(2)})`);
   if(body)body.setAttribute("transform",`scale(${(0.96+.06*Math.sin(Math.PI*t)).toFixed(3)})`);
  }
  if(a.page==="verified-profile"){
   const wing=5+12*Math.sin(Math.PI*t),left=q(".part-wing-left"),right=q(".part-wing-right"),badge=q(".part-badge");
   if(left)left.setAttribute("transform",`rotate(${(-wing).toFixed(2)})`);
   if(right)right.setAttribute("transform",`rotate(${wing.toFixed(2)})`);
   if(badge)badge.setAttribute("transform",`translate(11 12) scale(${(0.92+.12*Math.sin(Math.PI*t)).toFixed(3)}) translate(-11 -12)`);
  }
 }
 updateAccents(a,t,x,y){
  const b=a.boundaries;
  const windows=[[b[1],b[2]],[b[2],b[3]],[b[3],b[4]],[b[1],b[4]]];
  const strength={};
  a.accents.forEach((name,i)=>{
   const [s,e]=windows[i];strength[name]=Math.sin(Math.PI*clamp((t-s)/(e-s),0,1));
  });
  if(a.ring){
   const s=.55+strength.ring*.75;
   a.ring.setAttribute("transform",`scale(${s.toFixed(3)})`);
   a.ring.setAttribute("opacity",(strength.ring*.55).toFixed(3));
  }
  if(a.flavorEl){
   const angle=Math.PI*2*t+a.phase+1.2;
   const radius=24+strength.orbit*18;
   const fx=Math.cos(angle)*radius,fy=Math.sin(angle)*radius*.58;
   const fs=.52+strength.highlight*.34;
   a.flavorEl.setAttribute("transform",`translate(${fx.toFixed(1)} ${fy.toFixed(1)}) rotate(${(Math.sin(angle)*24).toFixed(1)}) scale(${fs.toFixed(3)})`);
   a.flavorEl.setAttribute("opacity",(.38+strength.highlight*.62).toFixed(3));
  }
  if(a.trailEl){
   a.trail.push({x,y});if(a.trail.length>18)a.trail.shift();
   const inv=1/Math.max(.001,a.baseScale);
   const d=a.trail.map((p,i)=>`${i?"L":"M"}${((p.x-x)*inv).toFixed(1)} ${((p.y-y)*inv).toFixed(1)}`).join(" ");
   a.trailEl.setAttribute("d",d);
   a.trailEl.setAttribute("opacity",(strength.trail*.34).toFixed(3));
  }
 }
 toggleAudio(forceOn){
  if(!this.audio)this.audio=new SceneAudio(this.kind,this.volume);
  this.enabled=forceOn?true:!this.enabled;
  if(this.enabled)this.audio.start();else this.audio.stop();
  this.svg.setAttribute("data-sound",this.enabled?"on":"off");
 }
 setVolume(v){this.volume=v;if(this.audio)this.audio.setVolume(v)}
}
class SceneAudio{
 constructor(kind,volume){this.kind=kind;this.volume=volume;this.timers=[];this.enabled=false}
 ensure(){
  if(this.ctx)return;
  const AC=window.AudioContext||window.webkitAudioContext;if(!AC)return;
  this.ctx=new AC();this.master=this.ctx.createGain();this.master.gain.value=0;
  this.comp=this.ctx.createDynamicsCompressor();this.master.connect(this.comp);this.comp.connect(this.ctx.destination);
  const len=this.ctx.sampleRate*3,buf=this.ctx.createBuffer(1,len,this.ctx.sampleRate),d=buf.getChannelData(0);
  let last=0;for(let i=0;i<len;i++){const white=Math.random()*2-1;last=(last+.025*white)/1.025;d[i]=(last*3.2+white*.28)*.72}
  this.noiseBuffer=buf;
  this.wind=this.bed("bandpass",this.kind==="desert-snow"?760:this.kind==="lava-snow"?520:430,.55,.035);
  this.texture=this.bed("highpass",this.kind==="thundercloud-wheat"?2600:this.kind==="desert-snow"?4200:1800,.7,.008);
  this.rumble=this.bed("lowpass",this.kind==="lava-snow"?120:82,.4,this.kind==="desert-snow"?.012:.026);
 }
 bed(type,freq,q,gain){
  const src=this.ctx.createBufferSource();src.buffer=this.noiseBuffer;src.loop=true;
  const filter=this.ctx.createBiquadFilter();filter.type=type;filter.frequency.value=freq;filter.Q.value=q;
  const g=this.ctx.createGain();g.gain.value=gain;const pan=this.ctx.createStereoPanner?this.ctx.createStereoPanner():null;
  src.connect(filter);filter.connect(g);if(pan){g.connect(pan);pan.connect(this.master)}else g.connect(this.master);
  src.start();return{src,filter,gain:g,pan,base:gain,baseFreq:freq};
 }
 start(){this.ensure();if(!this.ctx)return;this.enabled=true;this.ctx.resume();
  this.master.gain.cancelScheduledValues(this.ctx.currentTime);
  this.master.gain.linearRampToValueAtTime(this.volume*.9,this.ctx.currentTime+.7);this.schedule();}
 stop(){this.enabled=false;this.clearTimers();if(this.ctx)this.master.gain.linearRampToValueAtTime(0,this.ctx.currentTime+.35)}
 suspend(){if(this.ctx&&this.enabled)this.ctx.suspend()}
 resume(){if(this.ctx&&this.enabled)this.ctx.resume()}
 setVolume(v){this.volume=v;if(this.ctx&&this.enabled)this.master.gain.linearRampToValueAtTime(v*.9,this.ctx.currentTime+.15)}
 clearTimers(){this.timers.forEach(clearTimeout);this.timers=[]}
 later(fn,ms){const id=setTimeout(()=>{if(this.enabled)fn()},ms);this.timers.push(id)}
 schedule(){
  this.clearTimers();
  const thunder=()=>{this.thunder();this.later(thunder,rand(9000,19000))};
  const crackle=()=>{this.crackle(rand(.25,1));this.later(crackle,rand(180,950))};
  const animal=()=>{this.animal(rand(-.7,.7));this.later(animal,this.kind==="desert-snow"?rand(9000,18000):rand(6500,14000))};
  if(this.kind==="thundercloud-wheat"){this.later(thunder,rand(1800,4200));this.later(()=>this.grasshopper(),rand(2500,6000))}
  if(this.kind==="lava-snow"){crackle();this.later(()=>this.steam(rand(-.5,.5),.5),2600)}
  if(this.kind==="desert-snow"){this.later(()=>this.grainGust(),2200)}
  this.later(animal,rand(3200,7000));
 }
 frame(gust,p){
  if(!this.ctx||!this.enabled)return;const t=this.ctx.currentTime,speed=clamp(p.speed,0,2.4);
  const windBase=this.kind==="desert-snow"?.045:this.kind==="lava-snow"?.04:.034;
  this.wind.gain.gain.setTargetAtTime(windBase*(.55+gust*.75+speed*.55),t,.18);
  this.wind.filter.frequency.setTargetAtTime(this.wind.baseFreq*(0.82+gust*.45+speed*.22+(1-p.y)*.18),t,.2);
  const texBase=this.kind==="thundercloud-wheat"?.016:this.kind==="desert-snow"?.014:.01;
  this.texture.gain.gain.setTargetAtTime(texBase*(.35+gust*.9+speed*.8),t,.12);
  this.rumble.gain.gain.setTargetAtTime(this.rumble.base*(.7+gust*.35),t,.3);
  if(this.wind.pan)this.wind.pan.pan.setTargetAtTime((p.x-.5)*.55,t,.2);
  if(this.texture.pan)this.texture.pan.pan.setTargetAtTime((p.x-.5)*.8,t,.12);
 }
 pointer(p){if(this.ctx&&this.enabled&&p.speed>1.5&&Math.random()<.35)this.touch(p,p.speed*.35)}
 noiseBurst(dur,type,freq,q,gain,pan,rate){
  if(!this.ctx||!this.enabled)return;const t=this.ctx.currentTime;
  const src=this.ctx.createBufferSource();src.buffer=this.noiseBuffer;src.loop=true;src.playbackRate.value=rate||1;
  const f=this.ctx.createBiquadFilter();f.type=type;f.frequency.value=freq;f.Q.value=q;
  const g=this.ctx.createGain();g.gain.setValueAtTime(0,t);g.gain.linearRampToValueAtTime(gain,t+Math.min(.04,dur*.2));
  g.gain.exponentialRampToValueAtTime(.0001,t+dur);
  const p=this.ctx.createStereoPanner?this.ctx.createStereoPanner():null;
  src.connect(f);f.connect(g);if(p){p.pan.value=clamp(pan||0,-1,1);g.connect(p);p.connect(this.master)}else g.connect(this.master);
  src.start(t,rand(0,2));src.stop(t+dur+.05);
 }
 tone(f0,f1,dur,type,gain,pan,curve){
  if(!this.ctx||!this.enabled)return;const t=this.ctx.currentTime,o=this.ctx.createOscillator(),g=this.ctx.createGain();
  o.type=type||"sine";o.frequency.setValueAtTime(f0,t);
  if(curve==="exp")o.frequency.exponentialRampToValueAtTime(Math.max(30,f1),t+dur);else o.frequency.linearRampToValueAtTime(f1,t+dur);
  g.gain.setValueAtTime(0,t);g.gain.linearRampToValueAtTime(gain,t+.025);g.gain.exponentialRampToValueAtTime(.0001,t+dur);
  const p=this.ctx.createStereoPanner?this.ctx.createStereoPanner():null;
  o.connect(g);if(p){p.pan.value=clamp(pan||0,-1,1);g.connect(p);p.connect(this.master)}else g.connect(this.master);
  o.start(t);o.stop(t+dur+.05);
 }
 thunder(){this.noiseBurst(rand(2.8,4.6),"lowpass",rand(65,110),.45,.34,rand(-.45,.45),.42);
  this.noiseBurst(1.4,"lowpass",180,.5,.08,rand(-.3,.3),.55)}
 crackle(strength){const n=Math.floor(rand(2,7));
  for(let i=0;i<n;i++)this.later(()=>this.noiseBurst(rand(.025,.09),"bandpass",rand(900,3400),5,rand(.015,.06)*(strength||1),rand(-.8,.8),rand(.8,1.5)),i*rand(25,110));}
 steam(pan,strength){this.noiseBurst(rand(.7,1.4),"highpass",2400,.7,.035*(strength||1),pan,1.15)}
 grainGust(){this.noiseBurst(rand(1.6,3),"bandpass",rand(1500,2600),.8,.045,rand(-.5,.5),1.25);
  for(let i=0;i<18;i++)this.later(()=>this.noiseBurst(.035,"highpass",5200,2,.012,rand(-.8,.8),1.5),i*rand(35,95));
  this.later(()=>this.grainGust(),rand(4200,9000));}
 grasshopper(){for(let i=0;i<14;i++)this.later(()=>this.tone(6200,5900,.035,"sine",.012,rand(-.6,.6)),i*72);
  this.later(()=>this.grasshopper(),rand(7000,15000));}
 chirp(pan,base){const b=base||rand(2400,3300);
  this.tone(b,b*1.35,.11,"sine",.035,pan,"exp");this.later(()=>this.tone(b*1.18,b*.82,.13,"sine",.03,pan,"exp"),130);
  if(Math.random()<.6)this.later(()=>this.tone(b*.92,b*1.42,.09,"sine",.026,pan,"exp"),300);}
 croak(pan){this.tone(rand(210,260),105,.28,"sawtooth",.045,pan,"exp");
  this.noiseBurst(.22,"bandpass",620,2,.025,pan,.7);
  this.later(()=>this.tone(190,96,.24,"sawtooth",.035,pan,"exp"),330);}
 coyote(pan){[0,260,560].forEach((ms,i)=>this.later(()=>this.tone(720+i*90,980+i*70,.18,"sine",.026,pan,"exp"),ms));
  this.later(()=>this.tone(880,620,.85,"sine",.022,pan,"exp"),980);}
 animal(pan){
  if(this.kind==="thundercloud-wheat")this.chirp(pan,rand(2500,3400));
  else if(this.kind==="lava-snow"){if(Math.random()<.55)this.croak(pan);else this.chirp(pan,rand(3300,4200))}
  else{if(Math.random()<.28)this.coyote(pan);else this.chirp(pan,rand(2800,3900))}
 }
 pop(page,x){const pan=(x-.5)*1.4,index=PAGES.indexOf(page);
  if(this.kind==="thundercloud-wheat"){this.noiseBurst(.16,"highpass",3200,1,.028,pan,1.3);if(index%2===0)this.chirp(pan,2900+index*180)}
  else if(this.kind==="lava-snow"){this.crackle(.8);this.steam(pan,.45)}
  else{this.noiseBurst(.2,"bandpass",2100+index*260,1.1,.03,pan,1.25);if(index===4)this.chirp(pan,3500)}
 }
 touch(p,speed){const pan=(p.x-.5)*1.5,strength=clamp(.45+speed*.35,.45,1.25);
  if(this.kind==="thundercloud-wheat"){
   for(let i=0;i<12;i++)this.later(()=>this.noiseBurst(.035,"highpass",3600,1.4,.018*strength,pan+rand(-.15,.15),1.45),i*rand(18,55));
   this.noiseBurst(.55,"bandpass",900,.8,.035*strength,pan,1.1);
  }else if(this.kind==="lava-snow"){this.steam(pan,strength);this.crackle(strength)}
  else{
   this.noiseBurst(.28,"bandpass",760,1.2,.05*strength,pan,.72);
   this.tone(1180,760,.16,"sine",.018*strength,pan,"exp");
   for(let i=0;i<10;i++)this.later(()=>this.noiseBurst(.03,"highpass",4800,2,.014*strength,pan+rand(-.2,.2),1.5),i*rand(20,60));
  }
 }
}
function init(){
 const root=document.documentElement&&document.documentElement.tagName.toLowerCase()==="svg"?document.documentElement:null;
 const svgs=root?[root]:Array.from(document.querySelectorAll("svg.qwen-overlay"));
 window.AHSingularScenes=svgs.map(s=>new SingularScene(s));
 document.querySelectorAll("[data-scene-volume]").forEach(input=>{
  input.addEventListener("input",()=>window.AHSingularScenes.forEach(s=>s.setVolume(Number(input.value))));
 });
 document.querySelectorAll("[data-scene-stop]").forEach(btn=>{
  btn.addEventListener("click",()=>window.AHSingularScenes.forEach(s=>{if(s.enabled)s.toggleAudio(false)}));
 });
}
if(document.readyState==="loading")document.addEventListener("DOMContentLoaded",init);else init();
})();
