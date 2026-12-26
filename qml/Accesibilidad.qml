import QtQuick
import Libilos
Pagina { id: p; property var app; titulo: "Accesibilidad"; hueco: 20
    Elector { titulo: "Tamaño del texto"; valor: Tema.a.texto; opciones: [["normal", "Normal"], ["grande", "Grande"], ["enorme", "Enorme"]]; onElegido: x => p.app.poner("texto", x) }
    Pieza { width: parent.width; height: mu.height + 32; Texto { id: mu; x: 18; y: 16; width: parent.width - 36; text: "Así se leerán los mensajes, los menús y las apps de LibilOS." } }
    Grupo { Fila { titulo: "Contraste alto"; detalle: "Colores más marcados y bordes en todos los controles"; interruptor: true; valor: Tema.a.contraste === "si"; onToque: p.app.poner("contraste", valor ? "no" : "si") }
        Fila { titulo: "Reducir movimiento"; detalle: "Quita las animaciones"; interruptor: true; valor: p.app.pref("quieto", "no") === "si"; onToque: p.app.poner("quieto", valor ? "no" : "si") }
        Fila { titulo: "Audio en un solo canal"; detalle: "Todo suena igual en ambos oídos"; interruptor: true; valor: p.app.pref("mono", "no") === "si"; onToque: p.app.poner("mono", valor ? "no" : "si") } }
}
