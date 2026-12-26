import QtQuick
import Libilos
Pagina { id: p; property var app; titulo: "Idioma y teclado"; readonly property var f: app.fechas; Component.onCompleted: nucleo.orden({ o: "fecha" })
    readonly property var nombres: ({ es_MX: "Español de México", es_ES: "Español de España", es_AR: "Español de Argentina", es_CO: "Español de Colombia", es_US: "Español de Estados Unidos", en_US: "English" })
    Rotulo { text: "Formato de fechas y números" }
    Grupo { Repeater { model: p.f.idiomas || []; Fila { required property string modelData; titulo: p.nombres[modelData.split(".")[0]] || modelData; fin: p.f.idioma === modelData ? "✓" : ""; onToque: nucleo.orden({ o: "idioma", v: modelData }) } } }
    Nota { text: "La interfaz de LibilOS está en español por ahora." }
    Rotulo { text: "Teclado" }
    Grupo { Fila { titulo: "Mayúscula al empezar una frase"; interruptor: true; valor: p.app.pref("teclaMayus", "si") === "si"; onToque: p.app.poner("teclaMayus", valor ? "no" : "si") } Fila { titulo: "Sugerir palabras"; detalle: "Aprende de lo que escribes, sin salir del teléfono"; interruptor: true; valor: p.app.pref("teclaSugiere", "si") === "si"; onToque: p.app.poner("teclaSugiere", valor ? "no" : "si") } Fila { titulo: "Punto con doble espacio"; interruptor: true; valor: p.app.pref("teclaPunto", "si") === "si"; onToque: p.app.poner("teclaPunto", valor ? "no" : "si") } Fila { titulo: "Vibrar al escribir"; interruptor: true; valor: p.app.pref("vibraTecla", "no") === "si"; onToque: p.app.poner("vibraTecla", valor ? "no" : "si") } }
}
