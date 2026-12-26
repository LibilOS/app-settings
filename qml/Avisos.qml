import QtQuick
import Libilos
Pagina { id: p; property var app; titulo: "Notificaciones"; Component.onCompleted: nucleo.orden({ o: "apps" })
    readonly property var m: app.pref("avisosApps", ({}))
    readonly property var modos: ({ si: "Permitidas", callada: "Sin sonido", no: "No permitidas" })
    function fijar(id, x) { const o = Object.assign({}, m); if (x === "si") delete o[id]; else o[id] = x; app.poner("avisosApps", o) }
    Elector { titulo: "Con el teléfono bloqueado, mostrar"; valor: p.app.pref("avisos", "app"); opciones: [["todo", "Todo"], ["app", "Solo la app"], ["cuenta", "Cuántas"]]; onElegido: x => p.app.poner("avisos", x) }
    Grupo { Fila { titulo: "No molestar por horario"; detalle: p.app.pref("nmDe", "22:00") + " a " + p.app.pref("nmA", "07:00"); interruptor: true; valor: p.app.pref("nmHora", "no") === "si"; onToque: p.app.poner("nmHora", valor ? "no" : "si") }
        Fila { titulo: "Empieza"; fin: p.app.pref("nmDe", "22:00"); flecha: true; onToque: p.hora("nmDe", "22:00") } Fila { titulo: "Termina"; fin: p.app.pref("nmA", "07:00"); flecha: true; onToque: p.hora("nmA", "07:00") } }
    function hora(k, d) { app.preguntar({ titulo: k === "nmDe" ? "Empieza" : "Termina", campo: { valor: app.pref(k, d), pista: "HH:MM", clase: Qt.ImhTime }, aceptar: "Guardar", hacer: x => { const q = x.trim().match(/^([01]?\d|2[0-3]):([0-5]\d)$/); if (q) app.poner(k, q[1].padStart(2, "0") + ":" + q[2]); else app.avisar("Escribe la hora así: 22:00") } }) }
    Rotulo { text: "Por app" }
    Grupo { Repeater { model: p.app.apps; Fila { required property var modelData; titulo: modelData.nombre; fin: p.modos[p.m[modelData.id] || "si"]; flecha: true; onToque: p.app.preguntar({ titulo: modelData.nombre, opciones: [["si", ""], ["callada", "Llegan al panel, sin mostrarse encima"], ["no", ""]].map(x => ({ n: p.modos[x[0]], d: x[1], si: (p.m[modelData.id] || "si") === x[0], f: () => p.fijar(modelData.id, x[0]) })) }) } } }
}
