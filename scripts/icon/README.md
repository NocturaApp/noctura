# Iconița Noctura

`noctura.svg` e sursa, o eclipsă: discul negru cu coroana coral și butonul de redare.
`Noctura.icns` se face din ea (din rădăcina proiectului, cu `rsvg-convert` din Homebrew):

    mkdir Noctura.iconset
    for s in 16 32 128 256 512; do
      rsvg-convert -w $s -h $s scripts/icon/noctura.svg -o Noctura.iconset/icon_${s}x${s}.png
      rsvg-convert -w $((s*2)) -h $((s*2)) scripts/icon/noctura.svg -o Noctura.iconset/icon_${s}x${s}@2x.png
    done
    iconutil -c icns Noctura.iconset -o scripts/icon/Noctura.icns && rm -r Noctura.iconset

`noctura.ico` e iconița lui `noctura.exe` pe Windows (o pune `crates/app/build.rs`). Pe Windows
iconița umple tot pătratul, fără marginea pe care o cere macOS, deci tăiem desenul la pătratul
rotunjit. Sub 48 de pixeli (bara de titlu, bara de activități) coroana subțire și stelele se
pierd, așa că mărimile mici vin din `noctura-small.svg`: un inel plin și butonul mai mare.
Fiecare mărime se desenează separat, nu se micșorează una mare:

    mkdir ico
    sed 's/viewBox="0 0 1024 1024"/viewBox="100 100 824 824"/' scripts/icon/noctura.svg > ico/full.svg
    for s in 16 20 24 32 40; do rsvg-convert -w $s -h $s scripts/icon/noctura-small.svg -o ico/$s.png; done
    for s in 48 64 96 128 256; do rsvg-convert -w $s -h $s ico/full.svg -o ico/$s.png; done
    python3 -c "from PIL import Image; s = (16, 20, 24, 32, 40, 48, 64, 96, 128, 256); i = [Image.open(f'ico/{n}.png') for n in s]; i[-1].save('scripts/icon/noctura.ico', sizes=[(n, n) for n in s], append_images=i[:-1])"
    rm -r ico

Iconița color din aplicație (`crates/app/assets/brand/`, mare și mică) e aceeași, tăiată la
marginile desenului, ca să stea aliniată cu textul:

    rsvg-convert -w 1024 -h 1024 scripts/icon/noctura.svg -o big.png
    python3 -c "from PIL import Image; im = Image.open('big.png'); im = im.crop(im.getbbox()); im.resize((160, 160), Image.LANCZOS).save('crates/app/assets/brand/noctura.png'); im.resize((56, 56), Image.LANCZOS).save('crates/app/assets/brand/noctura-small.png')"
    rm big.png

Logo-ul din aplicație (`crates/app/assets/icons/logo.svg`) e aceeași idee (inelul și butonul), într-o
singură culoare, ca aplicația să-l poată colora.
