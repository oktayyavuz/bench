pen() { local n=y$RANDOM; echo 'const o=workspace.windowList().filter(w=>w.normalWindow&&!/bench/.test(w.desktopFileName)).map(w=>{const g=w.frameGeometry;return w.desktopFileName.split(".").pop()+":"+[g.x,g.y,g.width,g.height].map(Math.round).join(",")}).sort().join(" "); console.info("PEN "+workspace.desktops.length+" "+o)' > "$G/$n.js"
  local i=$(qdbus6 org.kde.KWin /Scripting org.kde.kwin.Scripting.loadScript "$G/$n.js" $n); qdbus6 org.kde.KWin /Scripting/Script$i org.kde.kwin.Script.run >/dev/null; sleep .3; grep -a 'PEN ' "$C/kwin.log" | tail -1 | sed 's/.*PEN //'; }
"$BENCH" >"$C/bench.log" 2>&1 & sleep 1.8; cek acilis
fare 1404 251 :80 sol; sleep 6.5; cek acik
P="$(pen)"; esit "üç pencere yerine oturur" "1 code:0,0,1075,1080 konsole:1079,674,841,406 tarayici:1079,0,841,670" "$P"
esit "sunucu doğru komutla başlar" evet "$(grep -q 'working-directory=.*/Atlas .*sh -c npm run dev' "$C/istekler.txt" && echo evet)"
"$BENCH"; sleep .8; cek one
esit "ikinci pencere açılmaz" 1 "$(pgrep -fc "^$BENCH\$")"
fare 1271 251 :80 sol; sleep 1.8; esit "hepsi kapanır, sunucu durur" "1 |yok" "$(pen)|$([ -f "$G/sunucu" ] && echo var || echo yok)"
yaz defter; sleep .6; tus enter; sleep 3; cek defter; esit "arayıp Enter: sunucusuz proje iki pencereyle açılır" "1 code:0,0,1190,1080 konsole:1194,0,726,1080" "$(pen)"
esit "arayüzde hata yok" "" "$(grep -E 'TypeError|ReferenceError|Error:|is not (defined|a function|a type)|loop|bench:' "$C/bench.log" | sort -u | head -5)"
