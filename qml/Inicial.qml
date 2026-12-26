import QtQuick
import Libilos
Pagina { id: p; property var app; titulo: "Inicio y panel"; hueco: 20
    readonly property var usables: app.apps.filter(a => a.propia)
    function atajo(i) { const l = app.pref("atajos", ["linterna", "Cámara"]).slice(); app.preguntar({ titulo: i ? "Atajo derecho" : "Atajo izquierdo", opciones: [{ n: "Linterna", si: l[i] === "linterna", f: () => { l[i] = "linterna"; app.poner("atajos", l) } }].concat(usables.map(a => ({ n: a.nombre, si: l[i] === a.nombre, f: () => { l[i] = a.nombre; app.poner("atajos", l) } }))).concat([{ n: "Ninguno", f: () => { l[i] = ""; app.poner("atajos", l) } }]) }) }
    Elector { titulo: "Apps recientes"; valor: p.app.pref("recientes", "horizontal"); opciones: [["horizontal", "Lado"], ["vertical", "Lista"], ["pila", "Pila"], ["cuadricula", "Rejilla"]]; onElegido: x => p.app.poner("recientes", x) }
    Elector { titulo: "Reloj del bloqueo"; valor: p.app.pref("reloj", "grande"); opciones: [["grande", "Grande"], ["fino", "Fino"], ["apilado", "Apilado"], ["lateral", "Lateral"]]; onElegido: x => p.app.poner("reloj", x) }
    Rotulo { text: "Pantalla de bloqueo" }
    Grupo { Fila { titulo: "Atajo izquierdo"; fin: { const a = p.app.pref("atajos", ["linterna", "Cámara"])[0]; return a === "linterna" ? "Linterna" : a || "Ninguno" } flecha: true; onToque: p.atajo(0) } Fila { titulo: "Atajo derecho"; fin: { const a = p.app.pref("atajos", ["linterna", "Cámara"])[1]; return a === "linterna" ? "Linterna" : a || "Ninguno" } flecha: true; onToque: p.atajo(1) } }
    Grupo { Repeater { model: [["reloj", "Próxima alarma"], ["bateria", "Batería"], ["clima.ahora", "Clima"], ["calendario.agenda", "Agenda"]]; Fila { required property var modelData; titulo: modelData[1]; interruptor: true; valor: p.app.pref("bloqueo", ["reloj"]).includes(modelData[0]); onToque: { const l = p.app.pref("bloqueo", ["reloj"]); p.app.poner("bloqueo", valor ? l.filter(x => x !== modelData[0]) : l.concat([modelData[0]])) } } } }
    Nota { text: "Para mover apps, crear carpetas o agregar widgets, mantén pulsado el inicio. Para cambiar los botones del panel, ábrelo y toca Editar." }
}
