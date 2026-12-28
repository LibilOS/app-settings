import QtQuick
import Libilos
Pagina { id: p; property var app; titulo: "Idioma y teclado"; Component.onCompleted: nucleo.orden({ o: "fecha" })
    Rotulo { text: "Idioma y región" }
    Regiones { app: p.app }
    Nota { text: "LibilOS está en español por ahora. Tu elección la usan el navegador y las apps de otros." }
    Rotulo { text: "Teclado" }
    Grupo { Fila { titulo: "Mayúscula al empezar una frase"; interruptor: true; valor: p.app.pref("teclaMayus", "si") === "si"; onToque: p.app.poner("teclaMayus", valor ? "no" : "si") } Fila { titulo: "Sugerir palabras"; detalle: "Aprende de lo que escribes, sin salir del teléfono"; interruptor: true; valor: p.app.pref("teclaSugiere", "si") === "si"; onToque: p.app.poner("teclaSugiere", valor ? "no" : "si") } Fila { titulo: "Punto con doble espacio"; interruptor: true; valor: p.app.pref("teclaPunto", "si") === "si"; onToque: p.app.poner("teclaPunto", valor ? "no" : "si") } Fila { titulo: "Vibrar al escribir"; interruptor: true; valor: p.app.pref("vibraTecla", "no") === "si"; onToque: p.app.poner("vibraTecla", valor ? "no" : "si") } }
}
