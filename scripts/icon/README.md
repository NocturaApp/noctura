# Iconița Noctura

`noctura.svg` e sursa, o eclipsă: discul negru cu coroana coral și butonul de redare.
`Noctura.icns` se face din ea (din rădăcina proiectului, cu `rsvg-convert` din Homebrew):

    mkdir Noctura.iconset
    for s in 16 32 128 256 512; do
      rsvg-convert -w $s -h $s scripts/icon/noctura.svg -o Noctura.iconset/icon_${s}x${s}.png
      rsvg-convert -w $((s*2)) -h $((s*2)) scripts/icon/noctura.svg -o Noctura.iconset/icon_${s}x${s}@2x.png
    done
    iconutil -c icns Noctura.iconset -o scripts/icon/Noctura.icns && rm -r Noctura.iconset

`noctura.ico` e iconița lui `noctura.exe` pe Windows (o pune `crates/app/build.rs`):

    rsvg-convert -w 256 -h 256 scripts/icon/noctura.svg -o big.png
    python3 -c "from PIL import Image; Image.open('big.png').save('scripts/icon/noctura.ico', sizes=[(s, s) for s in (16, 24, 32, 48, 64, 128, 256)])"
    rm big.png

Iconița color din aplicație (`crates/app/assets/brand/`, mare și mică) e aceeași, tăiată la
marginile desenului, ca să stea aliniată cu textul:

    rsvg-convert -w 1024 -h 1024 scripts/icon/noctura.svg -o big.png
    python3 -c "from PIL import Image; im = Image.open('big.png'); im = im.crop(im.getbbox()); im.resize((160, 160), Image.LANCZOS).save('crates/app/assets/brand/noctura.png'); im.resize((56, 56), Image.LANCZOS).save('crates/app/assets/brand/noctura-small.png')"
    rm big.png

Logo-ul din aplicație (`crates/app/assets/icons/logo.svg`) e aceeași idee (inelul și butonul), într-o
singură culoare, ca aplicația să-l poată colora.
