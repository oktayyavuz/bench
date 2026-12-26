# Kaydedilen yerleşim ve ayrı sanal masaüstü
pen() { local n=y$RANDOM; echo 'const o=workspace.windowList().filter(w=>w.normalWindow&&!/bench/.test(w.desktopFileName)).map(w=>{const g=w.frameGeometry;return w.desktopFileName.split(".").pop()+":"+w.desktops.map(d=>d.name)+":"+[g.x,g.y,g.width,g.height].map(Math.round).join(",")}).sort().join(" "); console.info("PEN "+workspace.desktops.length+" "+o)' > "$G/$n.js"
  local i=$(qdbus6 org.kde.KWin /Scripting org.kde.kwin.Scripting.loadScript "$G/$n.js" $n); qdbus6 org.kde.KWin /Scripting/Script$i org.kde.kwin.Script.run >/dev/null; sleep .3; grep -a 'PEN ' "$C/kwin.log" | tail -1 | sed 's/.*PEN //'; }
Y="$HOME/Projects/Defter"; mkdir -p "$XDG_CONFIG_HOME/bench"; echo "{\"proje\":{\"$Y\":{\"ayri\":true,\"yer\":{\"terminal\":[0,0,0.3,0.5],\"editor\":[0.3,0.25,0.7,0.75]}}}}" > "$XDG_CONFIG_HOME/bench/ayar.json"
"$BENCH" >"$C/bench.log" 2>&1 & sleep 1.8; yaz defter; sleep .6; tus enter; sleep 3
esit "kayıtlı yerleşim, kendi masaüstünde" "2 code:Defter:580,274,1340,806 konsole:Defter:0,0,576,540" "$(pen)"
"$BENCH"; sleep 1; "$BENCH" kapat; sleep .3; "$BENCH" >>"$C/bench.log" 2>&1 & sleep 2; yaz defter; sleep 1.2; cek acik; fare 1271 251 :80 sol; sleep 1.8
esit "yeniden açılınca da kapatabilir, masaüstü silinir" "1 " "$(pen)"
esit "hata yok" "" "$(grep -E 'TypeError|ReferenceError|Error:|bench:' "$C/bench.log" | sort -u | head -5)"
