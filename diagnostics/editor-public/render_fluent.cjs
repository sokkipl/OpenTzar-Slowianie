// Approved icons from the comparison, plus the 3 tools in the actual RC1.
const {Resvg}=require('@resvg/resvg-js');
const fs=require('node:fs');
const path=require('node:path');
const shapes={
0:'<path d="M5 2.5h9l5 5v14H5z" fill="#ffffff" stroke="#66778a"/><path d="M14 2.5v5h5" fill="#dbe7f3" stroke="#66778a"/>',
1:'<path d="M2.5 6V4.5q0-1 1-1h6l2 2H20q1.5 0 1.5 1.5V18H2.5Z" fill="#eab84d" stroke="#b98227"/><path d="M2.5 9h19l-2 11H2.5z" fill="url(#gold)" stroke="#b98227"/>',
2:'<path d="M3 3h15l3 3v15H3z" fill="url(#blue)" stroke="#245fbd"/><rect x="7" y="3" width="10" height="7" rx="1" fill="#e9f4ff"/><path d="M13 4v5" stroke="#2768c2" stroke-width="2"/><rect x="6" y="13" width="12" height="8" rx="1" fill="#f3f8ff"/><path d="M8 16h8" stroke="#91acd0"/>',
3:'<path d="M5 2l13 12-6 .4-3 6-4-18z" fill="#fff" stroke="#344354" stroke-width="1.7" stroke-linejoin="round"/>',
4:'<path d="M5 5l14 14M19 5L5 19" stroke="#d43b44" stroke-width="3.3" stroke-linecap="round"/>',
5:'<rect x="4" y="2.5" width="16" height="19" rx="2" fill="#fff" stroke="#66778a"/><path d="M8 8h8M8 12h8M8 16h6" stroke="#536b86" stroke-width="1.6" stroke-linecap="round"/>',
6:'<rect x="2.5" y="3.5" width="19" height="17" rx="2" fill="#fff" stroke="#6482a4"/><path d="M3 6q0-2 2-2h14q2 0 2 2v2H3z" fill="url(#blue)"/><rect x="5.5" y="10.5" width="5" height="7.5" rx="1" fill="#9ab2cf"/><path d="M13 12h5m-5 4h5" stroke="#9ab2cf" stroke-linecap="round"/>',
7:'<rect x="2.5" y="3.5" width="19" height="17" rx="2.5" fill="#459fdb" stroke="#2579b6"/><path d="M3.3 7l5-3 5 2-2 5-5 1-3 5zM21 12l-5-2-4 3 2 6 7 1z" fill="#4ca86d"/><path d="M7 6l3 3m7 5l2 3" stroke="#c3e6bf" stroke-linecap="round"/>',
8:'<path d="M10 5L4 11l6 6M4 11h10c4 0 6 2 6 6" fill="none" stroke="#3677ce" stroke-width="2.7" stroke-linecap="round" stroke-linejoin="round"/>',
9:'<path d="M14 5l6 6-6 6m6-6H10c-4 0-6 2-6 6" fill="none" stroke="#3677ce" stroke-width="2.7" stroke-linecap="round" stroke-linejoin="round"/>',
10:'<rect x="2.5" y="3.5" width="19" height="17" rx="2.5" fill="#5aab78" stroke="#398459"/><rect x="6" y="7" width="12" height="10" rx="1" fill="none" stroke="#f4fff5" stroke-width="1.8"/><path d="M4.5 6l2 2m13-2l-2 2M4.5 18l2-2m13 2l-2-2" stroke="#d3f0d7" stroke-linecap="round"/>',
11:'<circle cx="12" cy="12" r="9" fill="#eaf3ff" stroke="#7ea7d5"/><path d="M9 8.5a3 3 0 1 1 4.5 2.6c-1.5 1-1.5 1.6-1.5 3" stroke="#3069a9" stroke-width="2" stroke-linecap="round" fill="none"/><circle cx="12" cy="17" r="1.1" fill="#3069a9"/>',
12:'<path d="M8 12V5a1.5 1.5 0 0 1 3 0v5-7a1.5 1.5 0 0 1 3 0v7-5a1.5 1.5 0 0 1 3 0v7-3a1.5 1.5 0 0 1 3 0v6c0 4-2 7-6 7h-2c-3 0-5-2-7-5l-3-4a1.7 1.7 0 0 1 2.5-2l3.5 3z" fill="#fff" stroke="#344354" stroke-width="1.4" stroke-linejoin="round"/>',
13:'<circle cx="12" cy="11" r="8" fill="#eaf3ff" stroke="#3677ce" stroke-width="2"/><circle cx="12" cy="11" r="3" fill="#3677ce"/><path d="M12 1v4m0 12v5M2 11h4m12 0h4" stroke="#3677ce" stroke-width="1.8" stroke-linecap="round"/>',
14:'<path d="M5 5v6h6M5 11a8 8 0 1 1 2 7" fill="none" stroke="#3677ce" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round"/>',
15:'<path d="M19 5v6h-6m6 0a8 8 0 1 0-2 7" fill="none" stroke="#3677ce" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round"/>'
};
const defs='<defs><linearGradient id="blue" x1="0" y1="0" x2="0" y2="100%"><stop stop-color="#65a8f4"/><stop offset="1" stop-color="#3077d8"/></linearGradient><linearGradient id="gold" x1="0" y1="0" x2="0" y2="100%"><stop stop-color="#ffe4a0"/><stop offset="1" stop-color="#f3c45d"/></linearGradient></defs>';
const all=[];
for(let i=0;i<16;i++){
 for(const bg of ['#f7f8fa','#dcecff']){
   const svg='<svg xmlns="http://www.w3.org/2000/svg" width="72" height="72" viewBox="0 0 24 24">'+defs+'<rect width="24" height="24" fill="'+bg+'"/><g stroke-width="1.1" stroke-linejoin="round">'+shapes[i]+'</g></svg>';
   const r=new Resvg(svg).render();
   if(r.width!==72||r.height!==72||r.pixels.length!==72*72*4)throw Error('wrong icon dimensions');
   const b=Buffer.from(r.pixels);
   for(let j=3;j<b.length;j+=4)if(b[j]!==255)throw Error('nonopaque icon');
   all.push(b);
 }
}
fs.writeFileSync(path.join(process.argv[2],'fluent-icons.rgba'),Buffer.concat(all));
