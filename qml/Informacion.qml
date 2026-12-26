import QtQuick
import Libilos
Pagina { id: p; property var app; titulo: "Información del teléfono"; readonly property var i: app.info || ({}); readonly property var f: i.ficha || ({}); readonly property var b: i.bateria || ({}); Component.onCompleted: nucleo.orden({ o: "info" })
    function dias(s) { const d = Math.floor(s / 86400), h = Math.floor(s % 86400 / 3600), m = Math.floor(s % 3600 / 60); return (d ? d + " d " : "") + (h ? h + " h " : "") + m + " min" }
    Pieza { width: parent.width; height: 128; r: 36; color: Tema.encendido; Column { anchors { left: parent.left; leftMargin: 24; right: parent.right; rightMargin: 24; verticalCenter: parent.verticalCenter } spacing: 2; Texto { width: parent.width; text: p.f.modelo || p.i.modelo || "Este equipo"; t: 28; font.weight: Font.Bold; color: Tema.sobreEncendido } Texto { text: "LibilOS " + (p.i.version || ""); t: 17; color: Tema.sobreEncendido } } }
    Rotulo { text: "Sistema" }
    Grupo { Fila { titulo: "LibilOS"; fin: p.i.version || "" } Fila { titulo: "Base"; fin: p.i.base || "" } Fila { titulo: "Kernel"; detalle: p.i.kernel || "" } Fila { titulo: "Compilación"; detalle: p.i.compilacion || "" } Fila { titulo: "Encendido desde hace"; fin: p.i.encendido ? p.dias(p.i.encendido) : "" } }
    Rotulo { text: "Equipo" }
    Grupo { Fila { titulo: "Procesador"; detalle: (p.f.procesador ? p.f.procesador + "\n" : "") + (p.i.nucleos || 0) + " núcleos" + (p.i.mhz ? " hasta " + (p.i.mhz / 1000).toFixed(1) + " GHz" : "") } Fila { visible: !!p.f.grafica; height: visible ? 66 : 0; titulo: "Gráficos"; fin: p.f.grafica || "" } Fila { titulo: "Memoria"; fin: Fecha.tamano(p.i.memoria || 0) } Fila { titulo: "Almacenamiento"; fin: p.i.disco ? Fecha.tamano(p.i.disco[1]) : ""; flecha: true; onToque: p.app.ir("almacenamiento") }
        Fila { titulo: "Batería"; fin: p.b.fabrica ? Math.round(p.b.fabrica) + " mAh" : p.b.hay === false ? "Sin batería" : ""; flecha: true; onToque: p.app.ir("bateria") } Fila { titulo: "Pantalla"; detalle: p.f.pantalla || (p.i.pantallas || []).join(", ") || "Desconocida" } }
    Rotulo { text: "Cámaras" }
    Grupo { visible: !!p.f.camaras; Repeater { model: p.f.camaras || []; Fila { required property var modelData; titulo: modelData[0]; fin: modelData[1] } } } Nota { visible: !!p.f.camaras; text: "Datos del fabricante para este modelo." }
    Nota { text: (p.i.camaras || []).length ? "Detectadas por el sistema: " + p.i.camaras.join(", ") : "El sistema todavía no detecta las cámaras de este equipo." }
    Grupo { Fila { titulo: "Reiniciar"; flecha: true; onToque: p.app.preguntar({ titulo: "¿Reiniciar el teléfono?", aceptar: "Reiniciar", hacer: () => nucleo.orden({ o: "energia", v: "reiniciar" }) }) } Fila { titulo: "Apagar"; flecha: true; onToque: p.app.preguntar({ titulo: "¿Apagar el teléfono?", aceptar: "Apagar", hacer: () => nucleo.orden({ o: "energia", v: "apagar" }) }) } }
}
