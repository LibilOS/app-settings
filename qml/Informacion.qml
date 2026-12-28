import QtQuick
import Libilos
Pagina { id: p; property var app; titulo: "Información del teléfono"; readonly property var i: app.info || ({}); readonly property var d: i.visto || ({}); readonly property var b: i.bateria || ({}); Component.onCompleted: nucleo.orden({ o: "info" })
    function dias(s) { const d = Math.floor(s / 86400), h = Math.floor(s % 86400 / 3600), m = Math.floor(s % 3600 / 60); return (d ? d + " d " : "") + (h ? h + " h " : "") + m + " min" }
    readonly property var pant: d.pantalla || null
    // Lo que se vende como 6 u 128 GB: la siguiente medida comercial a lo que se detecta.
    function comercial(b, u) { const g = b / u; return ([1, 2, 3, 4, 6, 8, 12, 16, 24, 32, 64, 128, 256, 512, 1024].find(x => x >= g) || Math.round(g)) + " GB" }
    function ghz(m) { return (m / 1000).toFixed(1) + " GHz" }
    function nucleos() { const l = d.nucleos || []; return l.length ? l.map((x, k) => x[0] + (k ? "" : x[0] === 1 ? " núcleo" : " núcleos") + " a " + ghz(x[1])).join(" y ") : (i.nucleos || 0) + " núcleos" }
    function pantalla() { if (!pant) return "Sin datos"; const q = Math.sqrt(pant[3] * pant[3] + pant[4] * pant[4]) / 25.4; return (q ? q.toFixed(1) + " pulgadas, " : "") + pant[0] + " × " + pant[1] + (pant[2] ? ", " + pant[2] + " Hz" : "") }
    Pieza { width: parent.width; height: 128; r: 36; color: Tema.encendido; Column { anchors { left: parent.left; leftMargin: 24; right: parent.right; rightMargin: 24; verticalCenter: parent.verticalCenter } spacing: 2; Texto { width: parent.width; text: p.d.modelo || p.i.nombre || "Este equipo"; t: 28; font.weight: Font.Bold; color: Tema.sobreEncendido } Texto { text: "LibilOS " + (p.i.version || ""); t: 17; color: Tema.sobreEncendido } } }
    Grupo { Fila { titulo: "Tu nombre"; fin: p.app.pref("nombre", "") || "Sin nombre"; flecha: true; onToque: p.app.preguntar({ titulo: "Tu nombre", texto: "Se queda en el teléfono.", campo: { pista: "Tu nombre", valor: p.app.pref("nombre", "") }, aceptar: "Guardar", hacer: v => p.app.poner("nombre", v.trim().replace(/\s+/g, " ").slice(0, 40)) }) } }
    Rotulo { text: "Sistema" }
    Grupo { Fila { titulo: "LibilOS"; fin: p.i.version || "" } Fila { titulo: "Base"; fin: p.i.base || "" } Fila { titulo: "Kernel"; detalle: p.i.kernel || "" } Fila { titulo: "Compilación"; detalle: p.i.compilacion || "" } Fila { titulo: "Encendido desde hace"; fin: p.i.encendido ? p.dias(p.i.encendido) : "" } }
    Rotulo { text: "Equipo" }
    Grupo { Fila { visible: !!p.d.variante; height: visible ? 66 : 0; titulo: "Variante"; fin: p.d.variante || "" }
        Fila { titulo: "Procesador"; detalle: (p.d.procesador ? p.d.procesador + "\n" : "") + p.nucleos() } Fila { visible: !!p.d.grafica; height: visible ? 66 : 0; titulo: "Gráficos"; fin: p.d.grafica || "" }
        Fila { titulo: "Memoria"; detalle: p.d.memoria ? Fecha.tamano(p.i.memoria || 0) + " disponibles para el sistema" : ""; fin: p.d.memoria ? p.comercial(p.d.memoria, 1073741824) : Fecha.tamano(p.i.memoria || 0) }
        Fila { titulo: "Almacenamiento"; detalle: p.d.disco && p.i.disco ? Fecha.tamano(p.i.disco[1]) + " para LibilOS" + (p.d.disco[1] ? ", chip " + p.d.disco[1] : "") : ""; fin: p.d.disco ? p.comercial(p.d.disco[0], 1e9) : p.i.disco ? Fecha.tamano(p.i.disco[1]) : ""; flecha: true; onToque: p.app.ir("almacenamiento") }
        Fila { titulo: "Batería"; fin: p.b.fabrica ? Math.round(p.b.fabrica) + " mAh" : p.b.hay === false ? "Sin batería" : ""; flecha: true; onToque: p.app.ir("bateria") }
        Fila { titulo: "Pantalla"; detalle: p.pantalla() + (p.d.tactil ? "\nTáctil " + p.d.tactil : "") } }
    Rotulo { visible: con.visible; text: "Conexiones y sensores" }
    Grupo { id: con; visible: fc.detalle + fs.detalle + fo.detalle !== ""
        Fila { id: fc; visible: !!detalle; titulo: "Conexiones"; detalle: (p.d.conexiones || []).join(", ") }
        Fila { id: fs; visible: !!detalle; titulo: "Sensores"; detalle: Fecha.mayus((p.i.sensores || []).join(", ")) }
        Fila { id: fo; visible: !!detalle; titulo: "Además"; detalle: Fecha.mayus([p.d.vibra ? "vibración" : "", p.d.flash ? "flash" : "", p.d.clavija ? "entrada de audífonos" : ""].filter(x => x).join(", ")) } }
    Rotulo { visible: cams.visible; text: "Cámaras" }
    Grupo { id: cams; visible: !!p.i.camaras; Repeater { model: p.i.camaras || []; Fila { required property var modelData; titulo: modelData.nombre; detalle: modelData.hay ? "Sensor " + modelData.sensor : "LibilOS todavía no la detecta"; fin: modelData.dato } } }
    Nota { visible: cams.visible; text: "Todo se lee del teléfono, salvo los megapíxeles, que son los del fabricante." }
    Grupo { Fila { titulo: "Reiniciar"; flecha: true; onToque: p.app.preguntar({ titulo: "¿Reiniciar el teléfono?", aceptar: "Reiniciar", hacer: () => nucleo.orden({ o: "energia", v: "reiniciar" }) }) } Fila { titulo: "Apagar"; flecha: true; onToque: p.app.preguntar({ titulo: "¿Apagar el teléfono?", aceptar: "Apagar", hacer: () => nucleo.orden({ o: "energia", v: "apagar" }) }) } }
}
