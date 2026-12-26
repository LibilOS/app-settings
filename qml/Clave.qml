import QtQuick
import Libilos
// Crear, cambiar o quitar el PIN o la contraseña. Con clave puesta, primero pide la actual.
Pagina { id: p; property var app; property string tipo: "pin"; property bool quitar: false
    property int paso: app && app.candado.tipo ? 0 : 1; property string actual: ""; property string nueva: ""; property string error: ""; property bool ocupado: false; property int espera: 0
    readonly property bool pin: (paso === 0 ? app.candado.tipo : tipo) === "pin"
    titulo: quitar ? "Quitar el bloqueo" : tipo === "pin" ? "PIN" : "Contraseña"
    Component.onDestruction: { actual = ""; nueva = "" }
    Timer { interval: 1000; repeat: true; running: p.espera > 0; onTriggered: p.espera-- }
    function facil(s) { const c = [...s].map(x => x.codePointAt(0)); return [-1, 0, 1].some(d => c.every((x, i) => !i || x - c[i - 1] === d)) }
    function revisar(x) { if (tipo === "pin") return !/^\d{6}$/.test(x) ? "El PIN debe tener seis números." : facil(x) ? "Ese PIN es muy fácil de adivinar. Evita series y repeticiones." : ""; return [...x].length < 8 ? "Usa al menos ocho caracteres." : facil(x) ? "Esa contraseña es muy fácil de adivinar. Evita series y repeticiones." : "" }
    function seguir(x) { if (ocupado || espera > 0 || !x) return; error = ""; campo.valor = ""; teclas.valor = ""
        if (paso === 0) { actual = x; ocupado = true; app.clave({ o: "probar", clave: x }) } else if (paso === 1) { error = revisar(x); if (!error) { nueva = x; paso = 2 } }
        else if (x !== nueva) { error = tipo === "pin" ? "No coinciden. Escríbelo de nuevo." : "No coinciden. Escríbela de nuevo."; nueva = ""; paso = 1 } else { ocupado = true; app.clave({ o: "poner", tipo: tipo, nueva: nueva, actual: actual }) } }
    Connections { target: nucleo; function onEvento(m) { if (m.t === "aviso") { p.ocupado = false; return } if (m.t !== "clave" || !p.ocupado) return; p.ocupado = false; p.espera = m.v.espera || 0
        if (!m.v.ok) { p.error = m.v.error === "No coincide." ? (p.pin ? "PIN incorrecto." : "Contraseña incorrecta.") : m.v.error; if (p.paso === 2) { p.nueva = ""; p.paso = 1 } return }
        if (p.paso === 0) { if (p.quitar) { p.paso = 3; p.ocupado = true; p.app.clave({ o: "quitar", actual: p.actual }) } else p.paso = 1; return }
        p.app.avisar(p.quitar ? "El teléfono quedó sin bloqueo." : p.tipo === "pin" ? "PIN guardado. Se pedirá al apagar la pantalla." : "Contraseña guardada. Se pedirá al apagar la pantalla."); p.app.atras() } }
    Texto { width: parent.width; t: 22; font.weight: Font.Bold; horizontalAlignment: p.pin ? Text.AlignHCenter : Text.AlignLeft; text: p.paso === 0 ? (p.pin ? "Escribe tu PIN actual" : "Escribe tu contraseña actual") : p.paso === 1 ? (p.pin ? "Elige un PIN de seis números" : "Elige una contraseña") : p.pin ? "Repite el PIN" : "Repite la contraseña" }
    // Alto fijo de dos líneas: el teclado no debe moverse bajo el dedo.
    Item { width: parent.width; height: Math.max(sub.height, 46 * Tema.escala); Texto { id: sub; width: parent.width; t: 17; horizontalAlignment: p.pin ? Text.AlignHCenter : Text.AlignLeft; color: p.error || p.espera > 0 ? Tema.malo : Tema.suave
        text: p.espera > 0 ? "Demasiados intentos. Espera " + Fecha.dura(p.espera) : p.ocupado ? "Un momento" : p.error ? p.error : p.paso === 1 ? (p.pin ? "Evita series como 123456." : "Ocho caracteres o más. Una frase corta es fácil de recordar.") : p.paso === 2 ? (p.pin ? "Memorízalo antes de seguir: sin él no podrás entrar." : "Memorízala antes de seguir: sin ella no podrás entrar.") : "Es para confirmar que eres tú." } }
    Column { id: teclas; visible: p.pin; property string valor: ""; anchors.horizontalCenter: parent.horizontalCenter; spacing: 22; opacity: p.ocupado || p.espera > 0 ? 0.45 : 1
        function pulsar(x) { if (p.ocupado || p.espera > 0) return; valor = x === "<" ? valor.slice(0, -1) : (valor + x).slice(0, 6); if (valor.length === 6) p.seguir(valor) }
        Row { anchors.horizontalCenter: parent.horizontalCenter; spacing: 16; Repeater { model: 6; Rectangle { required property int index; width: 16; height: 16; radius: 8; color: index < teclas.valor.length ? Tema.texto : "transparent"; border.width: 2; border.color: Tema.texto } } }
        Grid { anchors.horizontalCenter: parent.horizontalCenter; columns: 3; spacing: 10; Repeater { model: ["1", "2", "3", "4", "5", "6", "7", "8", "9", "", "0", "<"]
            Item { id: q; required property string modelData; width: 104; height: 68; Pieza { visible: q.modelData !== ""; anchors.fill: parent; r: 25; color: Tema.teclaPin; Accessible.role: Accessible.Button; Accessible.name: q.modelData === "<" ? "Borrar" : q.modelData
                Texto { visible: q.modelData !== "<"; anchors.centerIn: parent; text: q.modelData; font.pixelSize: 30; font.weight: Font.DemiBold; color: "#FFFFFF" } Trazo { visible: q.modelData === "<"; anchors.centerIn: parent; width: 28; height: 28; d: "M9 5h11v14H9l-6-7zM12 9.500l5 5M17 9.500l-5 5"; color: "#FFFFFF" } Toque { onToque: teclas.pulsar(q.modelData) } } } } } }
    Campo { id: campo; visible: !p.pin; width: parent.width; pista: "Contraseña"; secreto: true; onAceptar: p.seguir(valor) }
    Boton { visible: !p.pin; width: parent.width; texto: p.paso === 2 ? "Guardar" : "Continuar"; enabled: campo.valor.length > 0 && !p.ocupado && p.espera <= 0; onToque: p.seguir(campo.valor) }
}
