import QtQuick
import Libilos
import "."
// Datos de la conexión de una red y cómo obtiene su dirección. Tocar un dato lo copia.
Column { id: d; property var app; property string ruta; property var v: null; width: parent ? parent.width : 0; spacing: 14
    readonly property var n: v && v.ahora ? v.ahora : ({ ip: "", mascara: "", puerta: "", dns: [] })
    readonly property var filas: !v || !v.activa ? [] : [["Dirección IP", n.ip || "Sin dirección"], ["Máscara de red", n.mascara], ["Puerta de enlace", n.puerta], ["Servidores DNS", n.dns.join("\n")], ["Dirección IPv6", v.seis], ["Dirección MAC", v.mac]].filter(x => x[1])
    readonly property string enlace: !v || !v.activa ? "" : [v.frecuencia > 5900 ? "6 GHz" : v.frecuencia > 4000 ? "5 GHz" : v.frecuencia ? "2.4 GHz" : "", v.velocidad ? v.velocidad + " Mb/s" : "", v.senal ? "señal " + v.senal + " %" : ""].filter(x => x).join(" · ")
    Component.onCompleted: nucleo.orden({ o: "ip", ruta: ruta })
    Connections { target: nucleo; function onEvento(m) { if (m.t === "ip" && m.ruta === d.ruta) d.v = m; else if (m.t === "conexion" && m.estado !== "conectando") nucleo.orden({ o: "ip", ruta: d.ruta }) } }
    Timer { interval: 5000; repeat: true; running: d.visible && d.app.active && !!d.v && d.v.activa; onTriggered: nucleo.orden({ o: "ip", ruta: d.ruta }) }
    Grupo { Fila { titulo: "Dirección IP"; detalle: !d.v ? "" : d.v.fija ? d.v.puesta.ip : "La asigna la red"; fin: !d.v ? "" : d.v.fija ? "Fija" : "Automática"; flecha: true; onToque: if (d.v) d.app.abrir(cFija, { v: d.v }) } }
    Rotulo { visible: d.filas.length > 0; text: "Datos de la conexión" }
    Grupo { visible: d.filas.length > 0
        Fila { visible: !!d.enlace; titulo: "Enlace"; detalle: d.enlace }
        Repeater { model: d.filas; Fila { required property var modelData; titulo: modelData[0]; detalle: modelData[1]; onToque: { sistema.copiar(modelData[1]); d.app.avisar("Copiado") } } } }
    Component { id: cFija; IpFija { app: d.app; ruta: d.ruta } }
}
