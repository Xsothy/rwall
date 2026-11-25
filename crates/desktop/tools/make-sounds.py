"""Builds the ambient sounds that are compiled into rwall.exe (engine/sounds/*.ogg).

Downloads public-domain / CC0 recordings from Wikimedia Commons, cuts the parts used,
turns the loops into seamless loops (the end crossfades into the start), evens out
their loudness and encodes them as 48 kHz Ogg Vorbis. Needs ffmpeg with libvorbis.

    python engine/tools/make-sounds.py

Sources and licences are written to engine/sounds/SOURCES.md.
"""
import html, json, os, re, subprocess, sys, tempfile, urllib.parse, urllib.request

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.normpath(os.path.join(HERE, '..', 'sounds'))
CACHE = os.path.join(tempfile.gettempdir(), 'rwall-sound-sources')
UA = {'User-Agent': 'rwall-make-sounds/1.0 (personal wallpaper project)'}
COMMONS = 'https://commons.wikimedia.org/w/api.php'

# name: (Commons file, start s, length s, kind, mono, extra filter, loudness target)
#   kind "loop": the result loops seamlessly (a 4 s crossfade of its end into its start)
#   kind "once": a one-shot with short fades; levelled by peak instead of loudness
CLIPS = {
    'rain-light': ('Rain (1).ogg', 3.0, 44.0, 'loop', True, 'highpass=f=150', -26),
    'rain-heavy': ('Thunderstorm after hot summer day 17 minutes 01 of 04.ogg', 92.0, 56.0, 'loop', False, 'highpass=f=60', -24),
    'wind': ('Howling wind.ogg', 10.0, 54.0, 'loop', True, 'lowpass=f=4000', -24),
    'birds-dawn': ('Dawnchorus-uk.ogg', 845.0, 64.0, 'loop', True, 'highpass=f=700', -26),
    'birds-day': ('Reggelirigók.ogg', 10.0, 64.0, 'loop', True, 'highpass=f=700', -26),
    # (the compressor flattens a couple of loud knocks so they don't stand out every loop)
    'night': ('Country night noise.ogg', 8.0, 22.0, 'loop', True, 'highpass=f=1200,acompressor=threshold=0.02:ratio=20:attack=0.5:release=80', -28),
    'thunder-1': ('Thunderstorm after hot summer day 17 minutes 02 of 04.ogg', 94.0, 16.0, 'once', False, '', None),
    'thunder-2': ('Thunderstorm after hot summer day 17 minutes 02 of 04.ogg', 136.0, 15.0, 'once', False, '', None),
    'thunder-3': ('Thunderstorm after hot summer day 17 minutes 02 of 04.ogg', 223.0, 17.0, 'once', False, '', None),
    'thunder-4': ('Thunderstorm after hot summer day 17 minutes 01 of 04.ogg', 155.0, 18.0, 'once', False, '', None),
    'thunder-5': ('Thunderstorm after hot summer day 17 minutes 02 of 04.ogg', 20.0, 11.0, 'once', False, '', None),
    'gecko': ('Mating call of a male Tokay gecko (Gekko gecko).ogg', 2.0, 25.5, 'once', True, 'highpass=f=150', None),
    'owl': ('Barred Owl, Yellowstone National Park.oga', 0.0, 5.26, 'once', True, 'highpass=f=150', None),
}
XFADE = 4.0


def api(params):
    q = urllib.parse.urlencode({**params, 'format': 'json'})
    return json.load(urllib.request.urlopen(urllib.request.Request(f'{COMMONS}?{q}', headers=UA), timeout=60))


def info(title):
    r = api({'action': 'query', 'titles': 'File:' + title, 'prop': 'imageinfo', 'iiprop': 'url|extmetadata'})
    page = next(iter(r['query']['pages'].values()))
    ii = page['imageinfo'][0]
    md = ii['extmetadata']
    clean = lambda k: re.sub(r'<[^>]+>', '', md.get(k, {}).get('value', '')).strip()
    return {
        'url': ii['url'].split('?')[0], 'page': ii['descriptionurl'].split('?')[0],
        'license': clean('LicenseShortName'), 'artist': clean('Artist') or 'unknown', 'credit': clean('Credit'),
    }


def fetch(title, meta):
    os.makedirs(CACHE, exist_ok=True)
    path = os.path.join(CACHE, re.sub(r'[^\w.-]+', '_', title))
    if not os.path.exists(path) or os.path.getsize(path) < 10_000:
        with urllib.request.urlopen(urllib.request.Request(meta['url'], headers=UA), timeout=300) as r, open(path, 'wb') as f:
            f.write(r.read())
    return path


def ffmpeg(*args):
    return subprocess.run(['ffmpeg', '-hide_banner', '-nostdin', '-y', *args], capture_output=True, text=True, encoding='utf-8', errors='replace')


def measure(wav):
    """Integrated loudness (LUFS) and sample peak (dBFS)."""
    r = ffmpeg('-i', wav, '-af', 'ebur128=peak=sample', '-f', 'null', '-')
    loud = float(re.findall(r'I:\s+(-?[\d.]+) LUFS', r.stderr)[-1])
    peak = float(re.findall(r'Peak:\s+(-?[\d.]+) dBFS', r.stderr)[-1])
    return loud, peak


def build(name, clip, src):
    title, start, length, kind, mono, extra, target = clip
    tmp = os.path.join(CACHE, name + '.wav')
    ch = ['-ac', '1'] if mono else ['-ac', '2']
    pre = (extra + ',') if extra else ''
    if kind == 'loop':
        # a = source[start + X, start + L + X), b = source[start, start + X): the crossfade of a's
        # end into b gives a loop of length L whose last sample runs on into its first
        fc = (f'[0:a]{pre}aresample=48000,asplit=2[s1][s2];'
              f'[s1]atrim={start + XFADE}:{start + length + XFADE},asetpts=PTS-STARTPTS[a];'
              f'[s2]atrim={start}:{start + XFADE},asetpts=PTS-STARTPTS[b];'
              f'[a][b]acrossfade=d={XFADE}:c1=qsin:c2=qsin[out]')
    else:
        fc = (f'[0:a]{pre}aresample=48000,atrim={start}:{start + length},asetpts=PTS-STARTPTS,'
              f'afade=t=in:d=0.25,afade=t=out:st={max(0.0, length - 2.5)}:d=2.5[out]')
    r = ffmpeg('-i', src, '-filter_complex', fc, '-map', '[out]', *ch, '-c:a', 'pcm_s16le', tmp)
    if r.returncode:
        sys.exit(f'{name}: {r.stderr[-800:]}')
    loud, peak = measure(tmp)
    # loops to an even loudness, one-shots to a -1 dB peak; never above -1 dBFS
    gain = (target - loud) if target is not None else (-1.0 - peak)
    gain = min(gain, -1.0 - peak)
    out = os.path.join(OUT, name + '.ogg')
    q = '1' if mono else '2'
    r = ffmpeg('-i', tmp, '-af', f'volume={gain:.2f}dB', '-c:a', 'libvorbis', '-q:a', q, '-ar', '48000', '-map_metadata', '-1', out)
    if r.returncode:
        sys.exit(f'{name}: {r.stderr[-800:]}')
    os.remove(tmp)
    return loud + gain, os.path.getsize(out)


def main():
    os.makedirs(OUT, exist_ok=True)
    metas, rows, total = {}, [], 0
    for name, clip in CLIPS.items():
        title = clip[0]
        if title not in metas:
            metas[title] = info(title)
            lic = metas[title]['license']
            if not re.match(r'(?i)(cc0|public domain)', lic):
                sys.exit(f'{title}: licence is "{lic}", not CC0 or public domain')
        src = fetch(title, metas[title])
        loud, size = build(name, clip, src)
        total += size
        rows.append((name, clip, size))
        print(f'{name:12} {size / 1024:6.0f} KB  {loud:6.1f} LUFS  ({clip[3]})')
    print(f'total {total / 1024 / 1024:.2f} MB')

    lines = ['# Sounds built into rwall.exe', '',
             'Made by `engine/tools/make-sounds.py` from these recordings on Wikimedia Commons.',
             'All are public domain or CC0, so they can be shipped with no conditions; the',
             'authors are listed anyway, with thanks.', '',
             'A file with the same name in a `sounds` folder next to rwall.exe is played instead',
             'of the built-in one (Ogg Vorbis, any sample rate, mono or stereo).', '',
             '| File | Part used | Recording | Author | Licence |', '|---|---|---|---|---|']
    for name, (title, start, length, kind, *_), size in rows:
        m = metas[title]
        # (no e-mail addresses in the repo)
        artist = re.sub(r'\s*<[^>]*@[^>]*>', '', html.unescape(re.sub(r'\s+', ' ', m['artist'])))[:80].strip()
        lines.append(f'| {name}.ogg | {start:g}–{start + length:g} s ({"loop" if kind == "loop" else "one-shot"}) | [{title}]({m["page"]}) | {artist} | {m["license"]} |')
    open(os.path.join(OUT, 'SOURCES.md'), 'w', encoding='utf-8').write('\n'.join(lines) + '\n')


if __name__ == '__main__':
    main()
