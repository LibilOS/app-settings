import QtQuick
import Libilos
// Primer encendido. Todo se puede dejar para después y cambiar en Ajustes.
Pagina { id: p; property var app; property int paso: 0; libre: true; cabecera: false; titulo: ""
    readonly property var pasos: [
        { t: "Este es tu teléfono", d: "Vamos a dejarlo a tu gusto. Son tres pasos y puedes saltarte cualquiera.", i: "M7 3h10a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2zM10.500 18h3" },
        { t: "Conéctate a Wi-Fi", d: "Así se ajusta la hora, llegan las actualizaciones y funcionan Mapas y Clima.", b: "Elegir una red", s: "wifi", i: Tema.trazo("wifi") },
        { t: "Protégelo", d: "Elige un PIN o una contraseña: solo uno. Se pedirá al encender la pantalla.", b: "Crear bloqueo", s: "bloqueo", i: Tema.trazo("Bloqueo y seguridad") },
        { t: "Hazlo tuyo", d: "Claro u oscuro, color, fondo y tamaño de la letra.", b: "Ver apariencia", s: "apariencia", i: Tema.trazo("Apariencia") },
        { t: "Listo para usar", d: "Desliza hacia arriba para ver todas las apps y mantén pulsado el inicio para acomodarlo. Desde arriba se abren los ajustes rápidos.", i: "M5 12.500l4.500 4.500L19 7.500" }]
    readonly property var a: pasos[paso]; readonly property bool fin: paso === pasos.length - 1
    function sigue() { if (!fin) { paso++; return } app.poner("iniciado", "si"); Qt.quit() }
    cuerpo: [ Item { anchors { fill: parent; margins: 24 }
        Row { id: pt; y: 14; spacing: 8; Repeater { model: p.pasos.length; Pieza { required property int index; width: index === p.paso ? 34 : 14; height: 14; r: 7; border.width: 0; color: index <= p.paso ? Tema.encendido : Tema.campo; Behavior on width { NumberAnimation { duration: Tema.corto } } } } }
        // Arriba, lejos de «Continuar»: así dos toques seguidos no regresan.
        Boton { visible: p.paso > 0; anchors { right: parent.right; verticalCenter: pt.verticalCenter } width: 104; texto: "Atrás"; color: "transparent"; tinta: Tema.texto; onToque: p.paso-- }
        Pieza { id: di; anchors { top: pt.bottom; topMargin: 34; left: parent.left; right: parent.right } height: Math.max(120, Math.min(260, parent.height - tx.height - bo.height - 120)); r: 54; border.width: 0; color: [Tema.sol, "#A9C6F5", "#B8324F", "#1F7A5C", Tema.sol][p.paso]; Trazo { anchors.centerIn: parent; width: Math.min(130, parent.height * 0.6); height: width; d: p.a.i; grueso: 1.4; color: [0, 1, 4].includes(p.paso) ? "#12256B" : "#FFFFFF" } }
        Column { id: tx; anchors { top: di.bottom; topMargin: 26; left: parent.left; right: parent.right } spacing: 10; Texto { width: parent.width; text: p.a.t; t: 32; font.weight: Font.Bold } Texto { width: parent.width; text: p.a.d; t: 18; color: Tema.suave } }
        Column { id: bo; anchors { bottom: parent.bottom; left: parent.left; right: parent.right } spacing: 10
            Boton { visible: !!p.a.b; width: parent.width; texto: p.a.b || ""; onToque: p.app.ir(p.a.s) }
            Boton { width: parent.width; texto: p.fin ? "Empezar" : p.paso === 0 ? "Comenzar" : "Continuar"; color: p.a.b ? Tema.campo : Tema.encendido; tinta: p.a.b ? Tema.texto : Tema.sobreEncendido; onToque: p.sigue() } } } ]
}
