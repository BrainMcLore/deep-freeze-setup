"""Generate isolated test resources. Never read a local Minecraft installation."""
from pathlib import Path
from zipfile import ZipFile
from PIL import Image
for filename in ('cat.png','lake.png','app.ico','payload.zip'):
    if Path(filename).exists():
        raise SystemExit('Use a clean checkout')
for filename in ('cat.png','lake.png','app.ico'):
    Image.new('RGB',(64,64),'navy').save(filename)
base='UserData/instances/26.4mods/'
def string(value):
    return len(value).to_bytes(2,'big')+value
server=b'\x0a\x00\x00\x09'+string(b'servers')+b'\x0a\x00\x00\x00\x01'
server+=b'\x08'+string(b'name')+string(b'Deep Freeze')
server+=b'\x08'+string(b'ip')+string(b'example.invalid:25565')+b'\0\0'
with ZipFile('payload.zip','x') as out:
    for name in ('DeepFreeze.exe','DeepFreezeLauncher.exe',base+'LocalPack.exe'):
        out.writestr(name,b'test only')
    out.writestr(base+'instance.cfg',b'PreLaunchCommand=LocalPack.exe\n')
    out.writestr(base+'local-edition.flag',b'Deep Freeze Local')
    out.writestr(base+'minecraft/servers.dat',server)
