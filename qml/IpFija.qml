import QtQuick
import Libilos
import "."
// Dirección automática o fija. Si los datos no sirven, el núcleo deja la red como estaba.
Pagina { id: p; property var app; property string ruta; property var v: ({}); property bool aplica: false; titulo: "Dirección IP"
    // Se parte de lo que hay ahora: normalmente solo cambia el último número.
    readonly property var base: v.fija ? v.puesta : v.ahora || ({ ip: "", mascara: "", puerta: "", dns: [] })
    Component.onCompleted: { modo.valor = v.fija ? "fija" : "auto"; ip.valor = base.ip; ma.valor = base.mascara || "255.255.255.0"; pu.valor = base.puerta; d1.valor = base.dns[0] || ""; d2.valor = base.dns[1] || "" }
    Connections { target: nucleo; function onEvento(m) { if (m.t !== "ip_paso") return; p.aplica = m.estado === "aplicando"
        if (m.estado === "lista") { p.app.avisar(modo.valor === "fija" ? "Dirección fija guardada" : "Dirección automática"); p.app.atras() } else if (m.estado === "error") p.app.preguntar({ titulo: "No se cambió la dirección", texto: m.motivo, opciones: [{ n: "Entendido" }] }) } }
    Elector { id: modo; valor: "auto"; opciones: [["auto", "Automática"], ["fija", "Fija"]]; onElegido: x => { if (!p.aplica) valor = x } }
    Nota { text: modo.valor === "auto" ? "La red asigna la dirección. Es lo recomendable en casi todos los casos." : "Usa una dirección que ningún otro aparato tenga. Lo más seguro es reservarla también en el módem." }
    component Dato: Column { property alias valor: c.valor; property string nombre; width: parent.width; spacing: 6; visible: modo.valor === "fija"; Texto { x: 6; text: parent.nombre; t: 16; font.weight: Font.DemiBold } Campo { id: c; width: parent.width; pista: parent.nombre; clase: Qt.ImhFormattedNumbersOnly } }
    Dato { id: ip; nombre: "Dirección IP" } Dato { id: ma; nombre: "Máscara de red" } Dato { id: pu; nombre: "Puerta de enlace" } Dato { id: d1; nombre: "DNS principal" } Dato { id: d2; nombre: "DNS secundario, opcional" }
    Nota { visible: !!p.v.activa; text: "La conexión se cortará unos segundos al guardar." }
    Boton { width: parent.width; texto: p.aplica ? "Guardando" : "Guardar"; enabled: !p.aplica && (modo.valor === "auto" ? !!p.v.fija : !!(ip.valor.trim() && ma.valor.trim() && pu.valor.trim())); onToque: { p.aplica = true; nucleo.orden({ o: "ip_poner", ruta: p.ruta, fija: modo.valor === "fija", ip: ip.valor, mascara: ma.valor, puerta: pu.valor, dns: [d1.valor, d2.valor] }) } }
}
