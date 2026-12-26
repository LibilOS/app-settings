import QtQuick
import Libilos
Pagina { id: p; property var app; titulo: "Actualizaciones"; property var e: ({ fase: "" }); property var l: []; property bool falta: false
    Component.onCompleted: nucleo.orden({ o: "actualizar_estado" })
    Connections { target: nucleo; function onEvento(m) { if (m.t === "actualizar") { p.e = m.v; p.l = m.v.lista || []; p.falta = !!m.falta } } }
    readonly property bool activo: ["buscando", "bajando", "instalando"].includes(e.fase)
    Vacio { visible: p.falta; anchors.horizontalCenter: parent.horizontalCenter; icono: Iconos.bajar; texto: "Falta el servicio de actualizaciones"; detalle: "Instala el paquete libilos-paquetes." }
    Pieza { visible: !p.falta; width: parent.width; height: cu.height + 40; r: 32; Column { id: cu; x: 20; y: 20; width: parent.width - 40; spacing: 10
        Texto { width: parent.width; t: 24; font.weight: Font.Bold; text: ({ buscando: "Buscando", bajando: "Descargando", instalando: "Instalando", listo: "Actualizado" })[p.e.fase] || (p.l.length ? (p.l.length === 1 ? "Hay 1 actualización" : "Hay " + p.l.length + " actualizaciones") : "El sistema está al día") }
        Texto { visible: text; width: parent.width; t: 16; color: Tema.suave; text: p.activo ? p.e.detalle || "" : p.e.error || (p.e.revisado ? "Revisado " + Fecha.corta(Fecha.deSegundos(p.e.revisado)) : "Todavía no se ha buscado") }
        Rectangle { visible: p.activo; width: parent.width; height: 8; radius: 4; color: Tema.campo; Rectangle { height: 8; radius: 4; color: Tema.encendido; width: parent.width * Math.max(0.03, (p.e.progreso || 0) / 100) } } } }
    Boton { visible: !p.falta; width: parent.width; enabled: !p.activo; texto: p.l.length ? "Instalar todo" : "Buscar actualizaciones"; onToque: p.l.length ? p.app.preguntar({ titulo: "¿Instalar ahora?", texto: "Mantén el teléfono cargado. Puedes seguir usándolo." + (p.l.some(x => x.reinicia) ? " Al final habrá que reiniciar." : ""), aceptar: "Instalar", hacer: () => nucleo.orden({ o: "actualizar" }) }) : nucleo.orden({ o: "actualizar_buscar" }) }
    Boton { visible: p.e.reiniciar === true; width: parent.width; texto: "Reiniciar para terminar"; color: Tema.campo; tinta: Tema.texto; onToque: nucleo.orden({ o: "energia", v: "reiniciar" }) }
    Grupo { visible: p.l.length > 0; Repeater { model: p.l; Fila { required property var modelData; titulo: modelData.n; detalle: modelData.de + " a " + modelData.a } } }
    Grupo { visible: !p.activo && !!p.e.vuelta; Fila { titulo: "Volver a la versión anterior"; detalle: "Deshace la última actualización"; icono: Iconos.recargar; onToque: p.app.preguntar({ titulo: "¿Volver a la versión anterior?", texto: "Tus fotos, mensajes y apps se conservan. Puede hacer falta reiniciar.", aceptar: "Volver", hacer: () => nucleo.orden({ o: "actualizar_deshacer" }) }) } }
    Grupo { visible: !p.falta; Fila { titulo: "Buscar cada día"; detalle: "Solo con Wi-Fi; avisa antes de instalar"; interruptor: true; valor: p.app.pref("actualizaAuto", "si") === "si"; onToque: p.app.poner("actualizaAuto", valor ? "no" : "si") } }
}
