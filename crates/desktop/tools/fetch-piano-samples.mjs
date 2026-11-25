// Downloads the Salamander Grand Piano samples (Yamaha C5, by Alexander Holm, CC-BY 3.0)
// and converts them with ffmpeg to 48 kHz 16-bit stereo WAV, with the leading silence
// cut so notes sound the moment a key is clicked.
//
//   node crates/desktop/tools/fetch-piano-samples.mjs [output dir]
//
// Default output: crates/desktop/piano-samples (the installer ships it; rwall finds it next to
// wallpaper.toml or in a folder above rwall.exe).
import { mkdir, writeFile, rm } from 'node:fs/promises';
import { execFileSync } from 'node:child_process';
import { tmpdir } from 'node:os';
import { join, dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const BASE = 'https://tonejs.github.io/audio/salamander/';
const here = dirname(fileURLToPath(import.meta.url));
const out = resolve(process.argv[2] ?? join(here, '..', 'piano-samples'));

// one sample every 3 semitones: A0, C1, D#1, F#1, A1 ... C8
const names = ['A0'];
for (let o = 1; o <= 7; o++) names.push(`C${o}`, `Ds${o}`, `Fs${o}`, `A${o}`);
names.push('C8');

await mkdir(out, { recursive: true });
const tmp = join(tmpdir(), 'rwall-salamander');
await mkdir(tmp, { recursive: true });

for (const name of names) {
  const res = await fetch(BASE + name + '.mp3');
  if (!res.ok) throw new Error(`${name}: HTTP ${res.status}`);
  const mp3 = join(tmp, name + '.mp3');
  await writeFile(mp3, Buffer.from(await res.arrayBuffer()));
  const wav = join(out, name.replace('s', '#') + '.wav');
  execFileSync('ffmpeg', [
    '-y', '-loglevel', 'error', '-i', mp3,
    // cut the encoder's leading silence (keeps the hammer attack: -50 dB is well below it),
    // and stop after 7 s with a gentle fade: by then a note is nearly gone, and it saves memory
    '-af', 'silenceremove=start_periods=1:start_threshold=-50dB,afade=t=out:st=5.5:d=1.5',
    '-t', '7',
    '-ar', '48000', '-ac', '2', '-c:a', 'pcm_s16le', wav,
  ]);
  console.log('ok', wav);
}
await rm(tmp, { recursive: true, force: true });

await writeFile(join(out, 'LICENSE.txt'),
  'Salamander Grand Piano V3 by Alexander Holm, licensed CC-BY 3.0\r\n' +
  'https://creativecommons.org/licenses/by/3.0/\r\n' +
  'Samples via https://tonejs.github.io/audio/salamander/ (converted to WAV by fetch-piano-samples.mjs)\r\n');
console.log(`done: ${names.length} samples in ${out}`);
