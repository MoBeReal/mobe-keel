const fs=require('fs');let src=fs.readFileSync('engine.js','utf8');
const P=JSON.parse(process.argv[2]||'{}');if(P.steady)src=src.replace(/STEADY=\d+/,'STEADY='+P.steady);if(P.set)src=src.replace(/const SET=.*?;/,'const SET='+JSON.stringify(P.set)+';');
eval(src+';Object.assign(globalThis,{W,H,newGame,free,turn,rest,land,lean,throwOver,GOODS,arm,steady})');
function look(g,kLean){const n=g.now;let best=null;const seen=new Set;for(let r=0;r<4;r++){const c=turn(n.cells,r),k=JSON.stringify(c.slice().sort());if(seen.has(k))continue;seen.add(k);const w=Math.max(...c.map(p=>p[0])),h=Math.max(...c.map(p=>p[1]));
 for(let x=0;x+w<W;x++){let y=-h-1;while(free(g,c,x,y+1))y++;const t=g.hold.map(r=>r.slice());let over=0;for(const[a,b]of c){if(y+b<0)over++;else t[y+b][x+a]={good:n.good}}
  const keep=t.filter(r=>!r.every(Boolean)),full=H-keep.length;let m=0,holes=0,bump=0,hs=[];keep.forEach(r=>r.forEach((q,i)=>{if(q)m+=GOODS[q.good].weight*arm(i)}));
  for(let i=0;i<W;i++){let top=-1;keep.forEach((r,j)=>{if(r[i]){if(top<0)top=j}else if(top>=0)holes++});hs.push(top<0?0:keep.length-top)}
  for(let i=1;i<W;i++)bump+=Math.abs(hs[i]-hs[i-1]);const L=Math.abs(m/(steady(g)+2*full));
  const v=over*1000+holes*4+bump*.7+hs.reduce((a,b)=>a+b*b,0)*.06-full*8+kLean*(L*4+(L>1?40+60*(L-1):0));if(!best||v<best.v)best={v,c,x,y,holes}}}return best}
const N=P.n||60,CAP=P.cap||500;for(const [name,k,noise] of [['ignores the lean',0,0],['careless',.35,.25],['balances',1,0]]){let cr=0,rows=0,cap=0,full=0,even=0,done=0,al=0,ln=0;const all=[];
 for(let s=0;s<N;s++){const g=newGame('calm',s*77+1);let i=0;const q=()=>Math.abs(lean(g));while(!g.over&&i++<CAP){const b=look(g,k);if(noise&&Math.random()<noise){const w=Math.max(...b.c.map(p=>p[0]));const x=Math.max(0,Math.min(W-1-w,b.x+(Math.random()<.5?-1:1)));if(free(g,b.c,x,-Math.max(...b.c.map(p=>p[1]))-1))b.x=x}
   g.now.cells=b.c;g.now.x=b.x;g.now.y=-1-Math.max(...b.c.map(p=>p[1]));g.now.y=rest(g);land(g);al+=q();ln++}
  cr+=g.crates;all.push(g.crates);rows+=g.rows;even+=g.even;if(g.over==='capsized')cap++;else if(g.over==='full')full++;else done++}
 all.sort((a,b)=>a-b);console.log(name.padEnd(17),'median crates',all[N>>1],'rows',(rows/N).toFixed(1),'capsized',cap,'full',full,'still going',done,'avg lean',(al/ln).toFixed(2),'even stows/row',(even/rows).toFixed(2))}
