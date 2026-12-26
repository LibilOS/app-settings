import QtQuick
import Libilos
Pagina { id: p; property var app; titulo: "Compartir red"
    readonly property var c: app.compartida
    Component.onCompleted: nucleo.orden({ o: "compartir_leer" })
    Grupo { Fila { titulo: "Compartir Internet"; detalle: "Otros aparatos se conectan a este teléfono"; interruptor: true; valor: !!p.app.red.compartiendo; onToque: nucleo.orden({ o: "compartir", v: !p.app.red.compartiendo }) } }
    Grupo { visible: !!p.c; Fila { titulo: "Nombre"; fin: p.c ? p.c.nombre : ""; flecha: true; onToque: p.app.preguntar({ titulo: "Nombre de la red", campo: { valor: p.c.nombre, pista: "Nombre" }, aceptar: "Guardar", hacer: x => nucleo.orden({ o: "compartir_poner", nombre: x.trim(), clave: p.c.clave }) }) }
        Fila { titulo: "Contraseña"; detalle: p.c ? p.c.clave : ""; flecha: true; onToque: p.app.preguntar({ titulo: "Contraseña", texto: "De 8 a 63 letras o números.", campo: { valor: p.c.clave, pista: "Contraseña" }, aceptar: "Guardar", hacer: x => nucleo.orden({ o: "compartir_poner", nombre: p.c.nombre, clave: x }) }) } }
    Codigo { visible: !!p.c; width: Math.min(parent.width, 260); anchors.horizontalCenter: parent.horizontalCenter; filas: p.c ? p.c.qr : [] }
    Nota { text: "Al compartir, el teléfono deja la red Wi-Fi que esté usando y gasta los datos de tu plan. Cada aparato puede consumir mucho." }
}
