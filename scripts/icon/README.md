# Iconița Noctura

`noctura.svg` e sursa, o eclipsă: discul negru cu coroana coral și butonul de redare.
`Noctura.icns` se face din ea (din rădăcina proiectului, cu `rsvg-convert` din Homebrew):

    mkdir Noctura.iconset
    for s in 16 32 128 256 512; do
      rsvg-convert -w $s -h $s scripts/icon/noctura.svg -o Noctura.iconset/icon_${s}x${s}.png
      rsvg-convert -w $((s*2)) -h $((s*2)) scripts/icon/noctura.svg -o Noctura.iconset/icon_${s}x${s}@2x.png
    done
    iconutil -c icns Noctura.iconset -o scripts/icon/Noctura.icns && rm -r Noctura.iconset

Logo-ul din aplicație (`crates/app/assets/icons/logo.svg`) e aceeași idee (inelul și butonul), într-o
singură culoare, ca aplicația să-l poată colora.
