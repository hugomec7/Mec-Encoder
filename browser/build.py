"""Monta a extensão do Mec Encoder para cada navegador:

    python browser/build.py

- browser/src/            código comum (popup, background, botão em cima dos vídeos, textos, ícones)
- browser/manifest.*.json o manifest de cada um (firefox, chromium = Chrome e Edge)
- browser/dist/<nome>/     pasta pronta para carregar no navegador (Firefox: about:debugging; Chrome/Edge: Carregar sem compactação)
- Apps/MecEncoder/Extensoes/<Firefox|Edge>/X.Y.Z/MecEncoder-<Firefox|Edge>-X.Y.Z.zip  o zip para enviar à loja
  (o .xpi assinado do Firefox vai para a mesma pasta da versão)

O zip do Edge sai SEM o campo "key" (a loja dá o próprio ID); a pasta dist/chromium fica com ele, para quem carrega
sem compactação (Chrome) ter sempre o mesmo ID. Os dois manifests precisam ter a mesma versão.
"""
import json, pathlib, shutil, sys, zipfile

here = pathlib.Path(__file__).resolve().parent
src = here / 'src'
dist = here / 'dist'
out = pathlib.Path(r'D:\hugo\Projetos\Apps\MecEncoder\Extensoes')
TARGETS = {'firefox': 'Firefox', 'chromium': 'Edge'}   # o mesmo pacote serve para Chrome/Edge; vai para a loja do Edge

manifests = {t: json.loads((here / f'manifest.{t}.json').read_text(encoding='utf-8')) for t in TARGETS}
versions = {m['version'] for m in manifests.values()}
if len(versions) != 1:
    sys.exit(f'versões diferentes nos manifests: {versions}')
version = versions.pop()

for target, label in TARGETS.items():
    folder = dist / target
    shutil.rmtree(folder, ignore_errors=True)
    shutil.copytree(src, folder)
    man = manifests[target]
    (folder / 'manifest.json').write_text(json.dumps(man, ensure_ascii=False, indent=2) + '\n', encoding='utf-8')
    if out.is_dir():
        store = dict(man); store.pop('key', None)
        (out / label / version).mkdir(parents=True, exist_ok=True)
        z = out / label / version / f'MecEncoder-{label}-{version}.zip'
        with zipfile.ZipFile(z, 'w', zipfile.ZIP_DEFLATED) as zf:
            for f in sorted(p for p in folder.rglob('*') if p.is_file() and p.name != 'manifest.json'):
                zf.write(f, f.relative_to(folder).as_posix())
            zf.writestr('manifest.json', json.dumps(store, ensure_ascii=False, indent=2) + '\n')
        print(f'{label}: {folder}  +  {z}')
    else:
        print(f'{label}: {folder}')
