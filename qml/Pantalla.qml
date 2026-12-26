import QtQuick
import Libilos
Pagina { id: p; property var app; titulo: "Pantalla"
    Component.onCompleted: nucleo.orden({ o: "pantalla" })
    Deslizador { width: parent.width; nombre: "Brillo"; icono: Tema.trazo("Pantalla"); valor: p.app.brillo; onCambio: x => nucleo.orden({ o: "brillo", v: x }) }
    Grupo { Fila { titulo: "Brillo automático"; detalle: "Se ajusta con el sensor de luz"; interruptor: true; valor: p.app.pref("brilloAuto", "no") === "si"; onToque: p.app.poner("brilloAuto", valor ? "no" : "si") }
        Fila { titulo: "Girar la pantalla"; detalle: "Las apps giran con el teléfono"; interruptor: true; valor: p.app.pref("girar", false) === true; onToque: p.app.poner("girar", !valor) }
        Fila { titulo: "Apagar la pantalla"; fin: ({ 15: "15 segundos", 30: "30 segundos", 60: "1 minuto", 120: "2 minutos", 300: "5 minutos", 600: "10 minutos", 0: "Nunca" })[p.app.pref("reposo", 120)] || ""; flecha: true; onToque: p.app.preguntar({ titulo: "Apagar la pantalla tras", opciones: [[15, "15 segundos"], [30, "30 segundos"], [60, "1 minuto"], [120, "2 minutos"], [300, "5 minutos"], [600, "10 minutos"], [0, "Nunca"]].map(x => ({ n: x[1], d: x[0] === 0 ? "Gasta más batería y deja el teléfono abierto" : "", si: p.app.pref("reposo", 120) === x[0], f: () => p.app.poner("reposo", x[0]) })) }) } }
    Elector { titulo: "Modo"; valor: p.app.pref("modo", "claro"); opciones: [["claro", "Claro"], ["oscuro", "Oscuro"], ["auto", "Automático"]]; onElegido: x => p.app.poner("modo", x) }
    Nota { visible: p.app.pref("modo", "claro") === "auto"; text: "Oscuro de 19:00 a 7:00." }
    Elector { titulo: "Luz cálida"; valor: p.app.pref("calida", "no"); opciones: [["no", "Nunca"], ["noche", "De noche"], ["si", "Siempre"]]; onElegido: x => p.app.poner("calida", x) }
    Column { visible: p.app.pref("calida", "no") !== "no"; width: parent.width; spacing: 8; Texto { text: "Intensidad"; font.weight: Font.DemiBold } Deslizador { width: parent.width; nombre: "Intensidad de la luz cálida"; icono: Tema.trazo("nm"); valor: p.app.pref("calidez", 50); onCambio: x => { const n = Math.round(x / 10) * 10; if (n !== p.app.pref("calidez", 50)) p.app.poner("calidez", n) } } }
    Nota { visible: p.app.pref("calida", "no") !== "no"; text: "Reduce el azul de la pantalla." + (p.app.pref("calida", "no") === "noche" ? " De noche es de 20:00 a 7:00." : "") }
}
