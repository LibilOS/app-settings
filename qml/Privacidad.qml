import QtQuick
import Libilos
Pagina { id: p; property var app; titulo: "Privacidad"; Component.onCompleted: nucleo.orden({ o: "apps" })
    // Otra app pudo pedir un permiso mientras tanto.
    Connections { target: p.app; function onActiveChanged() { if (p.app.active) nucleo.orden({ o: "apps" }) } }
    readonly property var clases: [["ubicacion", "Ubicación", Iconos.lugar], ["camara", "Cámara", Iconos.camara], ["microfono", "Micrófono", Iconos.micro], ["contactos", "Contactos", Iconos.persona]]
    function dado(a, k) { return a.dados && a.dados[k] === true }
    Grupo { Fila { titulo: "Ubicación"; detalle: valor ? "Solo la usan las apps con permiso" : "Apagada, ninguna app puede saber dónde estás"; icono: Iconos.lugar; interruptor: true; valor: !!p.app.pref("ubicacion", false); onToque: p.app.poner("ubicacion", !valor) }
        Fila { visible: !!p.app.pref("ubicacion", false); titulo: "Usar Wi-Fi y redes móviles"; detalle: valor ? "Si el GPS tarda, envía las redes y antenas cercanas a BeaconDB" : "Apagado. Solo se usa el GPS"; interruptor: true; valor: !!p.app.pref("ubicacion_red", false)
            onToque: { if (valor) p.app.poner("ubicacion_red", false); else p.app.preguntar({ titulo: "¿Usar Wi-Fi y redes móviles?", texto: "Mapas y Clima te ubicarán antes dentro de edificios. Cuando el GPS tarde, el teléfono enviará a BeaconDB, un servicio de Internet, los identificadores de las redes Wi-Fi y antenas cercanas. Con eso el servicio puede saber dónde estás. No se envían los nombres de las redes.", aceptar: "Activar", hacer: () => p.app.poner("ubicacion_red", true) }) } } }
    Repeater { model: p.clases; Column { id: c; required property var modelData; readonly property var l: p.app.apps.filter(a => a.permisos.includes(modelData[0])); visible: l.length > 0; width: parent.width; spacing: 10
        Rotulo { text: c.modelData[1] } Grupo { Repeater { model: c.l; Fila { required property var modelData; titulo: modelData.nombre; detalle: modelData.dados && modelData.dados[c.modelData[0]] !== undefined ? "" : "Todavía no lo ha pedido"; interruptor: true; valor: p.dado(modelData, c.modelData[0]); onToque: nucleo.orden({ o: "permiso", id: modelData.id, permiso: c.modelData[0], v: !valor }) } } } } }
    Nota { text: "Cada app de LibilOS pregunta antes de usar la ubicación, la cámara o el micrófono. Las apps de Flathub además corren aisladas. LibilOS no envía datos de uso." }
}
