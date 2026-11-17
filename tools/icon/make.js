// Renders full.svg / foreground.svg to PNG with Chromium, then Pillow (make.py) cuts every icon size.
const {chromium}=require('playwright');const fs=require('fs');const path=require('path');
(async()=>{const b=await chromium.launch();const p=await b.newPage({viewport:{width:1024,height:1024}});
for(const n of ['full','foreground']){
  await p.setContent(`<body style="margin:0;background:transparent">${fs.readFileSync(path.join(__dirname,n+'.svg'),'utf8').replace('<svg ','<svg width="1024" height="1024" ')}</body>`);
  await p.screenshot({path:path.join(__dirname,n+'.png'),omitBackground:true});}
await b.close();
require('child_process').execFileSync('python3',['-I',path.join(__dirname,'make.py')],{stdio:'inherit'});})();
