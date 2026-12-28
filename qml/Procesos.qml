import QtQuick
import Libilos
// Qué está en uso ahora, y cuánto gasta cada cosa.
Pagina { id: p; property var app; titulo: todos ? "Todos los procesos" : "En uso ahora"; property bool todos: false; property var d: null
    function pct(c) { return c === null || c === undefined ? "—" : c > 0 && c < 1 ? "menos de 1 %" : Math.round(c) + " %" }
    // Las filas se rehacen al medir de nuevo: lo que se elige después vive en la página, no en la fila.
    function opciones(a) { p.app.preguntar({ titulo: a.nombre, opciones: (a.yo ? [] : [{ n: "Abrir", i: Iconos.rejilla, f: () => sistema.lanzar(a.id, []) }, { n: "Forzar cierre", d: "Si no responde", i: Iconos.cerrar, f: () => p.forzar(a) }]).concat([{ n: "Información de la app", i: Iconos.info, f: () => p.app.ir("app=" + a.id) }]) }) }
    function forzar(a) { p.app.preguntar({ titulo: "¿Cerrar " + a.nombre + " a la fuerza?", texto: "Úsalo si la app no responde. Puedes perder lo que no hayas guardado.", aceptar: "Cerrar", peligro: true, hacer: () => nucleo.orden({ o: "forzar", id: a.id }) }) }
    Component.onCompleted: nucleo.orden({ o: "procesos", v: true })
    Timer { interval: 2500; repeat: true; running: p.visible && p.app.active; onTriggered: nucleo.orden({ o: "procesos" }) }
    // La primera medida del procesador necesita otra para comparar: llega enseguida.
    Timer { interval: 700; running: true; onTriggered: nucleo.orden({ o: "procesos" }) }
    Connections { target: nucleo; function onEvento(m) { if (m.t === "procesos") p.d = m; else if (m.t === "forzada" && !p.todos) p.app.avisar(m.v ? "La app se cerró." : "La app no se pudo cerrar.") } }
    component Barra: Column { id: b; property string n; property string v; property real k; width: parent.width; spacing: 6
        Item { width: parent.width; height: bn.height; Texto { id: bn; text: b.n; font.weight: Font.DemiBold } Texto { anchors.right: parent.right; text: b.v; t: 16; color: Tema.suave } }
        Rectangle { width: parent.width; height: 12; radius: 6; color: Tema.campo; Rectangle { height: 12; radius: 6; color: Tema.encendido; width: Math.max(12, parent.width * Math.min(1, b.k)); Behavior on width { enabled: !Tema.quieto; NumberAnimation { duration: Tema.medio } } } } }
    Texto { visible: !p.d; text: "Midiendo" }
    Pieza { visible: !!p.d && !p.todos; width: parent.width; height: ce.height + 36; r: 32; Column { id: ce; x: 20; y: 18; width: parent.width - 40; spacing: 16
        Barra { n: "Memoria"; v: p.d ? Fecha.tamano(p.d.memoria[0]) + " de " + Fecha.tamano(p.d.memoria[1]) : ""; k: p.d ? p.d.memoria[0] / p.d.memoria[1] : 0 }
        Barra { n: "Procesador"; v: p.d ? p.pct(p.d.cpu) : ""; k: p.d ? (p.d.cpu || 0) / 100 : 0 } } }
    Rotulo { visible: !!p.d && !p.todos; text: "Apps abiertas" }
    Grupo { visible: !!p.d && !p.todos; Repeater { model: p.d && !p.todos ? p.d.apps.length : 0; Fila { required property int index; readonly property var modelData: p.d.apps[index] || ({ nombre: "", m: 0 }); titulo: modelData.nombre; detalle: "Procesador: " + p.pct(modelData.c); icono: modelData.trazo || Tema.trazo("Todas las apps"); fin: Fecha.tamano(modelData.m)
        onToque: p.opciones(modelData) } } }
    Grupo { visible: !!p.d && !p.todos; Fila { titulo: "Todos los procesos"; detalle: "También los del sistema"; fin: p.d ? String(p.d.v.length) : ""; flecha: true; onToque: p.app.verProcesos() } }
    Nota { visible: !!p.d && !p.todos; text: "Aunque una app esté abierta, casi no gasta batería si su procesador marca 0 %. No hace falta cerrarlas para ahorrar memoria: el sistema la recupera solo." }
    Grupo { visible: !!p.d && p.todos; Repeater { model: p.d && p.todos ? Math.min(40, p.d.v.length) : 0; Fila { required property int index; readonly property var modelData: p.d.v[index] || ({ n: "", m: 0, pid: "" }); titulo: modelData.n; detalle: "Procesador: " + p.pct(modelData.c) + ". Número " + modelData.pid; fin: Fecha.tamano(modelData.m) } } }
    Nota { visible: !!p.d && p.todos && p.d.v.length > 40; text: "Son los 40 que más memoria usan, de " + (p.d ? p.d.v.length : 0) + "." }
}
