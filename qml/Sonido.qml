import QtQuick
import Libilos
Pagina { id: p; property var app; titulo: "Sonido y vibración"
    Component.onCompleted: nucleo.orden({ o: "sonido" })
    Component.onDestruction: nucleo.orden({ o: "probar", tono: "" })
    readonly property var propios: [["campana", "Campana"], ["marimba", "Marimba"], ["amanecer", "Amanecer"], ["pulso", "Pulso"], ["gota", "Gota"], ["claro", "Claro"]]
    function nombre(t) { const x = propios.concat(app.sonido.tonos || []).find(x => x[0] === t); return x ? x[1] : t ? t.split("/").pop().replace(/\.[^.]+$/, "") : "" }
    function elegir(k, d, titulo, vol) { app.abrir(cTonos, { k: k, d: d, titulo: titulo, vol: vol }) }
    Elector { titulo: "El teléfono"; valor: p.app.pref("modoSonido", "sonido"); opciones: [["sonido", "Suena"], ["vibrar", "Vibra"], ["silencio", "Silencio"]]; onElegido: x => p.app.poner("modoSonido", x) }
    Nota { text: "Las alarmas suenan siempre, también en silencio." }
    Column { width: parent.width; spacing: 8; Texto { text: "Música y videos"; font.weight: Font.DemiBold } Deslizador { width: parent.width; nombre: "Volumen de música y videos"; icono: Tema.trazo("Sonido y vibración"); valor: p.app.sonido.volumen || 0; onCambio: x => nucleo.orden({ o: "volumen", v: x }) } }
    Repeater { model: [["volTimbre", "Llamadas", Iconos.llamar, "tonoTimbre", "campana"], ["volAviso", "Notificaciones", Tema.trazo("Notificaciones"), "tonoAviso", "gota"], ["volAlarma", "Alarmas", Iconos.alarma, "tonoAlarma", "amanecer"]]
        Column { required property var modelData; width: parent.width; spacing: 8; Texto { text: modelData[1]; font.weight: Font.DemiBold }
            Deslizador { width: parent.width; nombre: "Volumen de " + modelData[1].toLowerCase(); icono: modelData[2]; valor: p.app.pref(modelData[0], 80); onCambio: x => { const n = Math.round(x / 5) * 5; if (n === p.app.pref(modelData[0], 80)) return; p.app.poner(modelData[0], n); nucleo.orden({ o: "probar", tono: p.app.pref(modelData[3], modelData[4]), vol: n }) } } } }
    Rotulo { text: "Tonos" }
    Grupo { Fila { titulo: "Llamadas"; fin: p.nombre(p.app.pref("tonoTimbre", "campana")); flecha: true; onToque: p.elegir("tonoTimbre", "campana", "Tono de llamada", "volTimbre") }
        Fila { titulo: "Notificaciones"; fin: p.nombre(p.app.pref("tonoAviso", "gota")); flecha: true; onToque: p.elegir("tonoAviso", "gota", "Tono de notificación", "volAviso") }
        Fila { titulo: "Alarmas nuevas"; fin: p.nombre(p.app.pref("tonoAlarma", "amanecer")); flecha: true; onToque: p.elegir("tonoAlarma", "amanecer", "Tono de alarma", "volAlarma") } }
    Rotulo { text: "Vibración" }
    Grupo { Fila { titulo: "Al recibir llamadas"; interruptor: true; valor: p.app.pref("vibraTimbre", "si") === "si"; onToque: p.app.poner("vibraTimbre", valor ? "no" : "si") }
        Fila { titulo: "Con las notificaciones"; interruptor: true; valor: p.app.pref("vibraAviso", "si") === "si"; onToque: p.app.poner("vibraAviso", valor ? "no" : "si") }
        Fila { titulo: "Al escribir"; interruptor: true; valor: p.app.pref("vibraTecla", "no") === "si"; onToque: p.app.poner("vibraTecla", valor ? "no" : "si") } }
    Elector { titulo: "Ritmo"; valor: p.app.pref("ritmo", "normal"); opciones: [["corto", "Corto"], ["normal", "Normal"], ["largo", "Largo"], ["doble", "Doble"]]; onElegido: x => { p.app.poner("ritmo", x); nucleo.orden({ o: "probar", tono: "vibra:" + x, vol: 0, vibra: true }) } }
    Component { id: cTonos; Pagina { id: t; property string k; property string d; property string vol; Component.onDestruction: nucleo.orden({ o: "probar", tono: "" })
        Grupo { Repeater { model: p.propios.concat(p.app.sonido.tonos || []); Fila { required property var modelData; titulo: modelData[1]; fin: p.app.pref(t.k, t.d) === modelData[0] ? "✓" : ""; onToque: { p.app.poner(t.k, modelData[0]); nucleo.orden({ o: "probar", tono: modelData[0], vol: p.app.pref(t.vol, 80) }) } } } }
        Nota { text: "Para usar un sonido propio, ábrelo en Archivos y elige «Usar como tono», o cópialo a la carpeta Tonos de Música." } } }
}
