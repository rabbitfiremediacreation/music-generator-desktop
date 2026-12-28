// Measurement method of #509, with explicit project paths instead of temporary job IDs.
import fs from 'node:fs';
import { join } from 'node:path';

const [model, candidate, reference] = process.argv.slice(2);
if (!['htdemucs', 'htdemucs-6s'].includes(model) || !candidate || !reference)
  throw Error('Usage: node metrics.mjs htdemucs|htdemucs-6s CANDIDATE_DIR REFERENCE_DIR');
const roles = ['drums', 'bass', 'other', 'vocals'];
if (model === 'htdemucs-6s') roles.push('guitar', 'piano');
const derived = ['instrumental', ...roles.filter(r => r !== 'vocals').map(r => 'no_' + r)];
const frames = 396903;

function audio(folder, role) {
  const file = join(folder, role + '.wav');
  const buf = fs.readFileSync(file);
  const tag = i => buf.toString('ascii', i, i+4);
  if (tag(0) !== 'RIFF' || tag(8) !== 'WAVE') throw Error('Invalid WAV: ' + file);
  let format = false;
  for (let i = 12; i + 8 <= buf.length;) {
    const n = buf.readUInt32LE(i+4), p = i+8;
    if (p+n > buf.length) throw Error('Truncated WAV: ' + file);
    if (tag(i) === 'fmt ') {
      format = n >= 16 && buf.readUInt16LE(p) === 3 && buf.readUInt16LE(p+2) === 2
        && buf.readUInt32LE(p+4) === 44100 && buf.readUInt16LE(p+14) === 32;
    }
    if (tag(i) === 'data') {
      if (!format || n !== frames * 8) throw Error('Expected 396903 stereo frames, float32 at 44100 Hz: ' + file);
      const data = new Float32Array(frames*2);
      for (let j = 0; j < data.length; j++) data[j] = buf.readFloatLE(p + 4*j);
      if (!data.every(Number.isFinite)) throw Error('Invalid sample: ' + file);
      return data;
    }
    i = p + n + n%2;
  }
  throw Error('Missing data: ' + file);
}

function metrics(a,b) {
  let sum=0, ss=0, base=0, offset=0, err=0, max=0, peak=0;
  for(let i=0;i<a.length;i++){
    const d=a[i]-b[i];
    sum+=a[i]; ss+=a[i]*a[i]; base+=b[i]*b[i]; offset+=d; err+=d*d;
    max=Math.max(max,Math.abs(d)); peak=Math.max(peak,Math.abs(a[i]));
  }
  let min=Infinity, shift=0;
  for(let j=-64;j<=64;j++){
    let e=0;
    for(let i=128;i<a.length-128;i++){const d=a[i+j*2]-b[i]; e+=d*d;}
    if(e<min || (e===min && Math.abs(j)<Math.abs(shift))){shift=j; min=e;}
  }
  const db=x=>(10*Math.log10(x)).toFixed(2);
  return [db(ss/a.length),peak.toFixed(5),(sum/a.length).toExponential(3),db(ss/base),
    (offset/a.length).toExponential(2),db(base/err),max.toExponential(2),shift].join(' | ');
}
const tracks = {};
console.log('role | RMS dBFS | peak | DC | delta dB | delta DC | SNR dB | max error | delay frames');
for(const role of ['original',...roles,'instrumental','residual',...derived.slice(1)]){
  tracks[role]=audio(candidate, role);
  console.log(role,'|',metrics(tracks[role], audio(reference,role)));
}
const stems=roles.map(r=>tracks[r]);
let diff=0, comp=0;
for(let i=0;i<tracks.original.length;i++)
  diff=Math.max(diff,Math.abs(tracks.original[i]-(stems.reduce((acc,s)=>acc+s[i],0)+tracks.residual[i])));
for(const role of derived){
  const idx=roles.indexOf(role==='instrumental'?'vocals':role.slice(3));
  for(let i=0;i<tracks.original.length;i++)
    comp=Math.max(comp,Math.abs(tracks[role][i]-stems.reduce((acc,s,j)=>j===idx?acc:Math.fround(acc+s[i]),0)));
}
console.log('reconstruction',diff,'complements',comp);
