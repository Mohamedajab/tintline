// node tools/generate-fixtures.mjs /path/to/chalk/source/index.js
// Upstream revision: 72110019e147683f60e13fa0ff5c14a0c27cd9fe
import {pathToFileURL} from 'node:url';
import {writeFileSync} from 'node:fs';
const {Chalk}=await import(pathToFileURL(process.argv[2]));
const named=['reset','bold','dim','italic','underline','underlineDouble','underlineCurly',
 'underlineDotted','underlineDashed','overline','inverse','hidden','strikethrough','visible',
 'black','red','green','yellow','blue','magenta','cyan','white','gray','grey',
 'blackBright','redBright','greenBright','yellowBright','blueBright','magentaBright','cyanBright','whiteBright',
 'bgBlack','bgRed','bgGreen','bgYellow','bgBlue','bgMagenta','bgCyan','bgWhite','bgRedBright',
 'underlineRed','underlineBlueBright'];
const chains=named.map(n=>[n]);
chains.push(['bold','red'],['red','blue'],['bold','dim'],['underline','italic','bgBlue']);
for(const model of ['rgb','bgRgb','underlineRgb']) for(const rgb of [[0,0,0],[255,255,255],[85,170,255],[127,127,127],[250,40,90]])chains.push([[model,rgb]]);
for(const model of ['ansi256','bgAnsi256','underlineAnsi256'])for(const n of [0,7,8,15,16,42,196,231,232,255])chains.push([[model,n]]);
const texts=['','hello','first\nsecond','a\r\nb\n','界 café 🚀','a\x1b[39mb','a\x1b[22mb','a\x1b[0mb'];
const fixtures=[];
for(const level of [0,1,2,3])for(const ops of chains)for(const text of texts){
 let style=new Chalk({level});
 for(const op of ops)style=typeof op==='string'?style[op]:style[op[0]](...(Array.isArray(op[1])?op[1]:[op[1]]));
 fixtures.push({level,ops,text,expected:style(text)});
}
writeFileSync(new URL('../tests/parity.json',import.meta.url),JSON.stringify(fixtures));
console.log(`${fixtures.length} saved upstream styling comparisons`);
