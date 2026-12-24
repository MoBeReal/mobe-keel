// The rules of Keel. No drawing here, so simulated players can use them too.
const W=12,H=12,TOP=3;                       // the hold, and the rows above it where crates hang
const SHAPES={                               // three to five squares each
  bar3:['###'],corner:['##','#.'],boot:['##','##','#.'],boot2:['##','##','.#'],cradle:['#.#','###'],long:['####','#...'],long2:['####','...#']};
const SET=['bar3','bar3','corner','corner','boot','boot2','cradle','long','long2'];
const GOODS=[{name:'Tea',weight:1},{name:'Timber',weight:2},{name:'Iron',weight:4}];
const STEADY=100;                             // how much turning force tips the ship to its limit
const LIST_CRATES=2;                         // calm: crates you get to put a bad list right
function roll(g){let a=g.seed=g.seed+0x6D2B79F5|0;let t=Math.imul(a^a>>>15,1|a);t=t+Math.imul(t^t>>>7,61|t)^t;return((t^t>>>14)>>>0)/4294967296}
const cells=(name)=>SHAPES[name].flatMap((r,y)=>[...r].flatMap((c,x)=>c==='#'?[[x,y]]:[]));
function turn(c,n){for(let i=0;i<(n%4+4)%4;i++){const h=Math.max(...c.map(p=>p[1]));c=c.map(([x,y])=>[h-y,x])}return c}
function newGame(mode,seed=Date.now()){
  const g={mode,seed:seed|0,hold:Array.from({length:H},()=>Array(W).fill(null)),queue:[],bag:[],score:0,rows:0,crates:0,
    overboard:3,listing:0,over:null,id:0,even:0};
  while(g.queue.length<3)g.queue.push(draw(g));next(g);return g}
const port=g=>1+Math.floor(g.rows/6);
function draw(g){
  if(!g.bag.length){g.bag=SET.slice();for(let i=g.bag.length-1;i>0;i--){const j=Math.floor(roll(g)*(i+1));[g.bag[i],g.bag[j]]=[g.bag[j],g.bag[i]]}}
  const iron=Math.min(.12+.03*(port(g)-1),.3),tea=.38,r=roll(g);
  return{shape:g.bag.pop(),good:r<iron?2:r<iron+tea?0:1}}
function next(g){const n=g.queue.shift();g.queue.push(draw(g));const c=cells(n.shape),w=1+Math.max(...c.map(p=>p[0])),h=1+Math.max(...c.map(p=>p[1]));
  g.now={...n,cells:c,x:Math.floor((W-w)/2),y:-h}}
const free=(g,c,x,y)=>c.every(([a,b])=>{const X=x+a,Y=y+b;return X>=0&&X<W&&Y<H&&(Y<0?Y>=-TOP-2:!g.hold[Y][X])});
function move(g,d){if(!free(g,g.now.cells,g.now.x+d,g.now.y))return false;g.now.x+=d;return true}
function spin(g,d){const o=g.now,c=turn(o.cells,d),w0=Math.max(...o.cells.map(p=>p[0])),w1=Math.max(...c.map(p=>p[0]));
  const base=o.x+Math.round((w0-w1)/2);
  for(const k of[0,-1,1,-2,2])for(const u of[0,-1])if(free(g,c,base+k,o.y+u)){o.cells=c;o.x=base+k;o.y+=u;return true}return false}
function lower(g){if(!free(g,g.now.cells,g.now.x,g.now.y+1))return false;g.now.y++;return true}
function rest(g){let y=g.now.y;while(free(g,g.now.cells,g.now.x,y+1))y++;return y}
const arm=x=>x-(W-1)/2;                       // distance from the keel line
function force(g){let m=0;g.hold.forEach(r=>r.forEach((c,x)=>{if(c)m+=GOODS[c.good].weight*arm(x)}));return m}
const steady=g=>STEADY+2*Math.min(g.rows,40); // stowed cargo steadies the ship
const lean=g=>force(g)/steady(g);             // -1 to 1 is safe
function leanWith(g){                         // the lean if the crate were let go here
  const n=g.now,y=rest(g),hold=g.hold.map(r=>r.slice());for(const[a,b]of n.cells)if(y+b>=0)hold[y+b][n.x+a]={good:n.good};
  let m=0,full=0;hold.forEach(r=>{if(r.every(Boolean))full++;else r.forEach((c,x)=>{if(c)m+=GOODS[c.good].weight*arm(x)})});
  return m/(STEADY+2*Math.min(g.rows+full,40))}
function land(g){                             // the crate is let go where it is
  const n=g.now,id=++g.id,out={rows:[],points:0,even:false};g.crates++;
  if(n.cells.some(([,b])=>n.y+b<0)){g.over='full';for(const[a,b]of n.cells)if(n.y+b>=0)g.hold[n.y+b][n.x+a]={good:n.good,id};return out}
  for(const[a,b]of n.cells)g.hold[n.y+b][n.x+a]={good:n.good,id};
  g.hold.forEach((r,y)=>{if(r.every(Boolean))out.rows.push(y)});
  if(out.rows.length){out.before=g.hold.map(r=>r.slice());
    for(const y of out.rows){g.hold.splice(y,1);g.hold.unshift(Array(W).fill(null))}
    g.rows+=out.rows.length;const now=Math.abs(lean(g));out.even=now<=.2;if(out.even)g.even++;
    out.points=100*out.rows.length*out.rows.length*(out.even?2:1);
    const got=Math.floor(g.rows/6)-Math.floor((g.rows-out.rows.length)/6);if(got){out.port=true;g.overboard=Math.min(5,g.overboard+1)}}
  out.points+=n.cells.length;g.score+=out.points;
  const L=Math.abs(lean(g));
  if(g.mode==='calm'){if(L>1.7)g.over='capsized';else if(L>1){if(++g.listing>LIST_CRATES)g.over='capsized'}else g.listing=0}
  if(!g.over)next(g);return out}
function throwOver(g){if(!g.overboard||g.over)return false;g.overboard--;next(g);return true}
// Storm: the swell adds to the lean, and the ship can stand being too far over for only so long.
const swell=(g,t)=>g.mode==='storm'?Math.min(.55,.25+.05*(port(g)-1))*(Math.sin(t*.5)+.4*Math.sin(t*.93))/1.4:0;
const STAND=3;                               // seconds
const pace=g=>g.mode==='calm'?.9:Math.max(.17,.62*Math.pow(.88,port(g)-1)); // seconds a row
