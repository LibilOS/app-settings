import QtQuick
import Libilos
// Primer encendido. Solo el bloqueo es obligatorio; lo demás se puede dejar para después y cambiar en Ajustes.
Pagina { id: p; property var app; property int paso: 0; cabecera: false; titulo: ""; hueco: 18
    readonly property string nombre: String(app.pref("nombre", "")); readonly property bool protegido: !!app.candado.tipo; property string region0: ""; readonly property string region: app.fechas.idioma || ""
    onRegionChanged: if (!region0) region0 = region
    readonly property var pasos: [
        { k: "hola", t: "Este es tu teléfono", d: "Vamos a dejarlo a tu gusto. Solo el bloqueo es obligatorio; lo demás puedes cambiarlo después.", c: 0, i: "M7 3h10a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2zM10.500 18h3" },
        { k: "idioma", t: "Idioma y región", d: "LibilOS está en español por ahora. Tu elección la usan el navegador y las apps de otros.", c: 1, i: Iconos.mundo },
        { k: "nombre", t: "¿Cómo te llamas?", d: "Es para saludarte. Se queda en el teléfono y puedes dejarlo vacío.", c: 3, i: Iconos.persona },
        { k: "bloqueo", t: protegido ? "Ya está protegido" : "Protégelo", d: protegido ? (app.candado.tipo === "pin" ? "Tu PIN" : "Tu contraseña") + " se pedirá al encender el teléfono y la pantalla." : "Elige un PIN o una contraseña: solo uno. Hace falta para seguir. Memorízalo: sin él no podrás entrar.", c: 2, i: protegido ? "M5 12.500l4.500 4.500L19 7.500" : Tema.trazo("Bloqueo y seguridad") },
        { k: "wifi", t: "Conéctate a Wi-Fi", d: app.red.ssid ? "Conectado a " + app.red.ssid + "." : "Así se ajusta la hora, llegan las actualizaciones y funcionan Mapas y Clima.", b: "Elegir una red", s: "wifi", c: 1, i: Tema.trazo("wifi") },
        { k: "apariencia", t: "Hazlo tuyo", d: "Claro u oscuro, color, fondo y tamaño de la letra.", b: "Ver apariencia", s: "apariencia", c: 3, i: Tema.trazo("Apariencia") },
        { k: "fin", t: nombre ? "Listo, " + nombre : "Listo para usar", d: "Desliza hacia arriba para ver todas las apps y mantén pulsado el inicio para acomodarlo. Desde arriba se abren los ajustes rápidos." + (region0 && region !== region0 ? " La región elegida se aplicará al reiniciar." : ""), c: 0, i: "M5 12.500l4.500 4.500L19 7.500" }]
    readonly property var a: pasos[paso]; readonly property bool fin: paso === pasos.length - 1; readonly property bool falta: a.k === "bloqueo" && !protegido
    Component.onCompleted: { nucleo.orden({ o: "fecha" }); app.clave({ o: "estado" }) }
    // No se sale a medias: Atrás regresa un paso y en el primero no hace nada.
    alSalir: () => { if (paso > 0) paso--; return false }
    alVolver: () => app.clave({ o: "estado" })
    onPasoChanged: { flick.contentY = 0; if (a.k === "nombre") campo.valor = nombre; if (falta) app.clave({ o: "estado" }) }
    function sigue() {
        if (falta) return
        if (a.k === "nombre") { const n = campo.valor.trim().replace(/\s+/g, " "); p.forceActiveFocus(); if (n !== nombre) app.poner("nombre", n) }
        if (!fin) { paso++; return }
        // Sin bloqueo no se termina, aunque se haya quitado a medio camino.
        if (!protegido) { paso = pasos.findIndex(x => x.k === "bloqueo"); return }
        app.poner("iniciado", "si"); Qt.quit()
    }
    Item { width: parent.width; height: 62
        Row { id: pt; anchors { left: parent.left; bottom: parent.bottom; bottomMargin: 14 } spacing: 7; Repeater { model: p.pasos.length; Pieza { required property int index; width: index === p.paso ? 30 : 12; height: 12; r: 6; border.width: 0; color: index <= p.paso ? Tema.encendido : Tema.campo; Behavior on width { NumberAnimation { duration: Tema.corto } } } } }
        // Arriba, lejos de «Continuar»: así dos toques seguidos no regresan.
        Boton { visible: p.paso > 0; anchors { right: parent.right; verticalCenter: pt.verticalCenter } width: 104; texto: "Atrás"; color: "transparent"; tinta: Tema.texto; onToque: p.paso-- } }
    Pieza { width: parent.width; height: ["idioma", "nombre"].includes(p.a.k) ? 110 : Math.max(120, Math.min(250, p.height * 0.3)); r: 48; border.width: 0; color: [Tema.sol, "#A9C6F5", "#B8324F", "#1F7A5C"][p.a.c]; Trazo { anchors.centerIn: parent; width: Math.min(130, parent.height * 0.6); height: width; d: p.a.i; grueso: 1.4; color: p.a.c < 2 ? "#12256B" : "#FFFFFF" } }
    Texto { width: parent.width; text: p.a.t; t: 32; font.weight: Font.Bold; maximumLineCount: 3; elide: Text.ElideRight }
    Texto { width: parent.width; text: p.a.d; t: 18; color: Tema.suave }
    Regiones { visible: p.a.k === "idioma" && (p.app.fechas.idiomas || []).length > 0; app: p.app }
    Campo { id: campo; visible: p.a.k === "nombre"; width: parent.width; pista: "Tu nombre"; entrada.maximumLength: 40; clase: Qt.ImhNoPredictiveText; onAceptar: p.sigue() }
    pie: Column { x: p.margen; width: p.width - 2 * p.margen; spacing: 10; bottomPadding: 24; topPadding: 8
        Boton { visible: p.falta; width: parent.width; texto: "Crear un PIN"; onToque: p.app.abrir(cClave, { tipo: "pin" }) }
        Boton { visible: p.falta; width: parent.width; texto: "Usar contraseña"; color: Tema.campo; tinta: Tema.texto; onToque: p.app.abrir(cClave, { tipo: "clave" }) }
        Boton { visible: !!p.a.b; width: parent.width; texto: p.a.b || ""; onToque: p.app.ir(p.a.s) }
        Boton { visible: !p.falta; width: parent.width; texto: p.fin ? "Empezar" : p.paso === 0 ? "Comenzar" : "Continuar"; color: p.a.b ? Tema.campo : Tema.encendido; tinta: p.a.b ? Tema.texto : Tema.sobreEncendido; onToque: p.sigue() } }
    Component { id: cClave; Clave { app: p.app } }
}
