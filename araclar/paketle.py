#!/usr/bin/env python3
"""Derlenmiş bir uygulamayı Farika'nın kurabileceği imzalı yayına dönüştürür.

Kullanım: paketle.py <uygulama klasörü> <çıktı klasörü> <gizli anahtar>
"""

import base64
import datetime
import hashlib
import json
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile
from pathlib import Path

ICERIK = ["kur.sh", "kaldir.sh", "simge", "betik", "LICENSE", "Cargo.toml"]
ZORUNLU = ["kimlik", "ad", "program", "uygulama_kimligi", "renk"]
IKI_DILLI = ["ozet", "aciklama", "ozellikler", "yenilikler"]


def dosya_bilgisi(yol):
    veri = yol.read_bytes()
    return {
        "dosya": yol.name,
        "sha256": hashlib.sha256(veri).hexdigest(),
        "boyut": len(veri),
    }


def oku(kaynak):
    bilgi = json.loads((kaynak / "farika.json").read_text())
    cargo = (kaynak / "Cargo.toml").read_text()
    surum = re.search(r'^version = "(\d+\.\d+\.\d+)"$', cargo, re.M).group(1)
    # Yenilikler unutulmasın diye iki sürüm numarası da elle yükseltilir.
    if bilgi["surum"] != surum:
        sys.exit(f"farika.json {bilgi['surum']} diyor, Cargo.toml {surum}")
    for alan in ZORUNLU:
        if not bilgi.get(alan):
            sys.exit(f"farika.json: {alan} eksik")
    for alan in IKI_DILLI:
        if set(bilgi.get(alan, {})) != {"tr", "en"}:
            sys.exit(f"farika.json: {alan} iki dilde olmalı")
    return bilgi


def arsivle(kaynak, bilgi, hedef):
    def sade(oge):
        if "__pycache__" in oge.name:
            return None
        oge.uid = oge.gid = 0
        oge.uname = oge.gname = ""
        return oge

    program = kaynak / "target/release" / bilgi["program"]
    with tarfile.open(hedef, "w:gz") as tar:
        for ad in ICERIK:
            if (kaynak / ad).exists():
                tar.add(kaynak / ad, ad, filter=sade)
        tar.add(program, f"hazir/{bilgi['program']}", filter=sade)


def deb_yap(kaynak, bilgi, hedef):
    kimlik, uygulama = bilgi["kimlik"], bilgi["uygulama_kimligi"]
    with tempfile.TemporaryDirectory() as gecici:
        kok = Path(gecici) / "kok"

        def koy(yol, veri, kip=0o644):
            yol = kok / yol
            yol.parent.mkdir(parents=True, exist_ok=True)
            yol.write_bytes(veri if isinstance(veri, bytes) else veri.encode())
            yol.chmod(kip)

        def doldur(ad):
            metin = (kaynak / "betik" / ad).read_text()
            metin = metin.replace("@PROGRAM@", f"/usr/bin/{bilgi['program']}")
            return metin.replace("@SURUM@", bilgi["surum"])

        program = kaynak / "target/release" / bilgi["program"]
        koy(f"usr/bin/{bilgi['program']}", program.read_bytes(), 0o755)
        koy(f"usr/share/applications/{uygulama}.desktop", doldur(f"{uygulama}.desktop"))
        koy(f"usr/share/dbus-1/services/{uygulama}.service", doldur(f"{uygulama}.service"))
        koy(
            f"usr/share/icons/hicolor/scalable/apps/{uygulama}.svg",
            (kaynak / "simge" / f"{uygulama}.svg").read_bytes(),
        )
        koy(f"usr/share/doc/{kimlik}/copyright", (kaynak / "LICENSE").read_bytes())
        boyut = sum(d.stat().st_size for d in kok.rglob("*") if d.is_file()) // 1024
        koy(
            "DEBIAN/control",
            f"Package: {kimlik}\n"
            f"Version: {bilgi['surum']}\n"
            "Architecture: amd64\n"
            "Maintainer: FarukSavur <43204188+FarukSavur@users.noreply.github.com>\n"
            f"Installed-Size: {boyut}\n"
            "Depends: libgtk-4-1 (>= 4.14), libadwaita-1-0 (>= 1.5), tar, bash\n"
            "Recommends: pkexec, python3\n"
            "Section: admin\n"
            "Priority: optional\n"
            f"Homepage: https://github.com/FarukSavur/{kimlik}\n"
            f"Description: {bilgi['ozet']['en']}\n"
            f" {bilgi['aciklama']['en']}\n",
        )
        for klasor in [kok, *(d for d in kok.rglob("*") if d.is_dir())]:
            klasor.chmod(0o755)
        subprocess.run(
            ["dpkg-deb", "--root-owner-group", "--build", kok, hedef],
            check=True,
            stdout=subprocess.DEVNULL,
        )


def imzala(yol, anahtar):
    sonuc = subprocess.run(
        ["openssl", "pkeyutl", "-sign", "-rawin", "-inkey", anahtar, "-in", yol],
        check=True,
        capture_output=True,
    )
    Path(f"{yol}.imza").write_text(base64.b64encode(sonuc.stdout).decode() + "\n")


def main():
    if len(sys.argv) != 4:
        sys.exit(__doc__)
    kaynak, cikti, anahtar = map(Path, sys.argv[1:])
    bilgi = oku(kaynak)
    cikti.mkdir(parents=True, exist_ok=True)
    on_ek = f"{bilgi['kimlik']}-{bilgi['surum']}"

    paket = cikti / f"{on_ek}-x86_64.tar.gz"
    arsivle(kaynak, bilgi, paket)
    bilgi["paket"] = dosya_bilgisi(paket)

    if bilgi.pop("deb", False):
        deb = cikti / f"{bilgi['kimlik']}_{bilgi['surum']}_amd64.deb"
        deb_yap(kaynak, bilgi, deb)
        bilgi["deb"] = dosya_bilgisi(deb)

    if ekran := bilgi.get("ekran"):
        for dil, yol in ekran.items():
            hedef = cikti / f"ekran-{dil}{Path(yol).suffix}"
            shutil.copyfile(kaynak / yol, hedef)
            ekran[dil] = dosya_bilgisi(hedef)

    simge = kaynak / "simge" / f"{bilgi['uygulama_kimligi']}.svg"
    bilgi["simge_svg"] = simge.read_text()
    bilgi["tarih"] = datetime.datetime.now(datetime.timezone.utc).date().isoformat()

    surum = cikti / "surum.json"
    surum.write_text(json.dumps(bilgi, ensure_ascii=False, indent=2) + "\n")
    imzala(surum, anahtar)
    maddeler = "\n".join(f"- {m}" for m in bilgi["yenilikler"]["en"])
    turkce = "\n".join(f"- {m}" for m in bilgi["yenilikler"]["tr"])
    (cikti.parent / "notlar.md").write_text(f"{maddeler}\n\n---\n\n{turkce}\n")
    print(f"{on_ek}: {paket.stat().st_size / 1e6:.1f} MB")


if __name__ == "__main__":
    main()
