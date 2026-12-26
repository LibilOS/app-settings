import QtQuick
import Libilos
Pagina { id: p; property var app; titulo: "Apariencia"; hueco: 20
    Elector { titulo: "Modo"; valor: Tema.a.modo; opciones: [["claro", "Claro"], ["oscuro", "Oscuro"], ["auto", "Automático"]]; onElegido: x => p.app.poner("modo", x) }
    Column { width: parent.width; spacing: 8; Texto { text: "Color"; font.weight: Font.DemiBold }
        Row { spacing: 8; Repeater { model: [["cobalto", "Cobalto", "#2447B4"], ["verde", "Verde", "#056347"], ["grana", "Grana", "#91263E"], ["carbon", "Carbón", "#454C5C"]]
            Item { required property var modelData; width: (p.width - 2 * p.margen - 24) / 4; height: 66 + nm.height; Accessible.role: Accessible.RadioButton; Accessible.name: modelData[1]
                Pieza { anchors.horizontalCenter: parent.horizontalCenter; r: 21; width: 60; height: 60; color: "transparent"; border.width: Tema.a.tono === modelData[0] ? 3 : 0; border.color: Tema.encendido; Pieza { anchors.fill: parent; anchors.margins: 6; r: 17; color: modelData[2]; border.width: 0 } }
                Texto { id: nm; y: 64; width: parent.width; horizontalAlignment: Text.AlignHCenter; text: modelData[1]; t: 15 } Toque { onToque: p.app.poner("tono", modelData[0]) } } } } }
    Elector { titulo: "Fondo"; valor: Tema.a.fondo; opciones: [["piezas", "Piezas"], ["liso", "Liso"], ["imagen", "Imagen"]]; onElegido: x => { if (x === "imagen" && !Tema.a.imagen) p.app.abrir(cFondo); else p.app.poner("fondo", x) } }
    Boton { visible: Tema.a.fondo === "imagen"; width: parent.width; texto: "Elegir otra imagen"; color: Tema.campo; tinta: Tema.texto; onToque: p.app.abrir(cFondo) }
    Elector { titulo: "Forma de los iconos"; valor: Tema.a.forma; opciones: [["mosaico", "Mosaico"], ["circulo", "Círculo"], ["cuadrado", "Cuadrado"]]; onElegido: x => p.app.poner("forma", x) }
    Elector { titulo: "Nombres de las apps"; valor: Tema.a.nombres; opciones: [["si", "Mostrar"], ["no", "Ocultar"]]; onElegido: x => p.app.poner("nombres", x) }
    Elector { titulo: "Lista de apps"; valor: Tema.a.lista; opciones: [["cuadricula", "Cuadrícula"], ["lista", "Lista"]]; onElegido: x => p.app.poner("lista", x) }
    Column { width: parent.width; spacing: 8; Texto { text: "Transparencia: " + Tema.a.transp + " %"; font.weight: Font.DemiBold } Deslizador { width: parent.width; nombre: "Transparencia"; icono: Tema.trazo("Apariencia"); valor: Tema.a.transp * 2.5; onCambio: x => { const n = Math.round(x / 2.5 / 5) * 5; if (n !== Tema.a.transp) p.app.poner("transp", n) } } }
    Boton { visible: Tema.cambiado; width: parent.width; texto: "Volver a Mosaico"; color: Tema.campo; tinta: Tema.texto; onToque: { for (const k of ["modo", "tono", "lista", "forma", "nombres", "transp", "fondo"]) if (Tema.a[k] !== Tema.fabrica[k]) p.app.poner(k, Tema.fabrica[k]) } }
    Component { id: cFondo; Pagina { id: f; titulo: "Imagen de fondo"; libre: true; property var l: []; Component.onCompleted: nucleo.orden({ o: "imagenes" }) 
        Connections { target: nucleo; function onEvento(m) { if (m.t === "imagenes") f.l = m.v } }
        cuerpo: [GridView { anchors { fill: parent; margins: 12 } clip: true; cellWidth: Math.floor(width / 3); cellHeight: cellWidth * 1.6; model: f.l; boundsBehavior: Flickable.StopAtBounds
            delegate: Item { required property string modelData; width: GridView.view.cellWidth; height: GridView.view.cellHeight; Accessible.role: Accessible.Button; Accessible.name: modelData.split("/").pop(); Rectangle { anchors { fill: parent; margins: 4 } radius: 16; color: Tema.campo; clip: true; Image { anchors.fill: parent; fillMode: Image.PreserveAspectCrop; asynchronous: true; sourceSize.width: 300; source: "file://" + encodeURI(modelData).replace(/#/g, "%23").replace(/\?/g, "%3F") } } Toque { onToque: { p.app.poner("imagen", modelData); p.app.poner("fondo", "imagen"); p.app.avisar("Fondo cambiado"); p.app.atras() } } } },
            Vacio { visible: !f.l.length; anchors.centerIn: parent; icono: Iconos.imagen; texto: "No hay imágenes"; detalle: "Guarda alguna en la carpeta Imágenes." }] } }
}
