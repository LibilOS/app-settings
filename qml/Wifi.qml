import QtQuick
import Libilos
Pagina { id: p; property var app; titulo: "Wi-Fi"
    Component.onCompleted: nucleo.orden({ o: "redes" })
    Timer { interval: 15000; repeat: true; running: p.visible && !!p.app.red.wifi; onTriggered: nucleo.orden({ o: "redes" }) }
    function ondas(f) { return f > 60 ? Tema.trazo("wifi") : f > 30 ? "M8 15.500a5.700 5.700 0 0 1 8 0M12 19h.01M5 12a10 10 0 0 1 14 0" : "M8 15.500a5.700 5.700 0 0 1 8 0M12 19h.01" }
    function pedir(r) { app.preguntar({ titulo: r.ssid, texto: app.conexion.ssid === r.ssid && app.conexion.estado === "error" ? app.conexion.motivo : "Escribe la contraseña de la red.", campo: { pista: "Contraseña", secreto: true }, aceptar: "Conectar", hacer: c => { if (c) nucleo.orden({ o: "conectar", ssid: r.ssid, clave: c, seguridad: r.seguridad }) } }) }
    Connections { target: nucleo; function onEvento(m) { if (m.t === "conexion" && m.estado === "error") p.app.preguntar({ titulo: m.ssid, texto: m.motivo, opciones: [{ n: "Entendido" }] }) } }
    Texto { visible: p.app.red.hay === false; width: parent.width; text: "Este equipo no tiene Wi-Fi disponible ahora." }
    Grupo { visible: p.app.red.hay !== false; Fila { titulo: "Wi-Fi"; icono: Tema.trazo("wifi"); interruptor: true; valor: !!p.app.red.wifi; onToque: { nucleo.orden({ o: "wifi", v: !p.app.red.wifi }); if (!p.app.red.wifi) vuelve.restart() } } }
    Timer { id: vuelve; interval: 2500; onTriggered: nucleo.orden({ o: "redes" }) }
    Pieza { visible: p.app.red.conexion === 2; width: parent.width; height: cp.height + 32; Column { id: cp; x: 18; y: 16; width: parent.width - 36; spacing: 12; Texto { width: parent.width; text: "Esta red pide iniciar sesión en una página." } Boton { width: parent.width; texto: "Abrir la página"; onToque: sistema.abrir("http://detectportal.firefox.com/canonical.html") } } }
    Rotulo { visible: !!p.app.red.wifi; text: p.app.buscando && !p.app.redes.length ? "Buscando" : "Redes cercanas" }
    Grupo { visible: !!p.app.red.wifi && p.app.redes.length > 0
        Repeater { model: p.app.redes; Fila { required property var modelData; readonly property bool entra: p.app.conexion.ssid === modelData.ssid && p.app.conexion.estado === "conectando"; titulo: modelData.ssid; detalle: entra ? "Conectando" : modelData.activa ? "Conectado" : modelData.ruta ? "Guardada" : modelData.seguridad ? "Protegida" : "Abierta, sin cifrar"; icono: p.ondas(modelData.fuerza); flecha: !!modelData.ruta
            onLarga: if (modelData.ruta) p.app.abrir(cUna, { ruta: modelData.ruta })
            onToque: { if (modelData.activa) p.app.abrir(cUna, { ruta: modelData.ruta }); else if (modelData.ruta) nucleo.orden({ o: "conectar", ssid: modelData.ssid, clave: "", seguridad: modelData.seguridad }); else if (!modelData.seguridad) p.app.preguntar({ titulo: modelData.ssid, texto: "Es una red abierta: otras personas podrían ver lo que envías por páginas sin cifrar.", aceptar: "Conectar", hacer: () => nucleo.orden({ o: "conectar", ssid: modelData.ssid, clave: "", seguridad: "" }) }); else p.pedir(modelData) } } } }
    Grupo { visible: p.app.red.hay !== false
        Fila { titulo: "Redes guardadas"; icono: Iconos.lista; fin: p.app.guardadas.length ? String(p.app.guardadas.length) : ""; flecha: true; onToque: p.app.abrir(cGuardadas) }
        Fila { titulo: "Agregar una red oculta"; icono: Iconos.mas; flecha: true; onToque: p.app.abrir(cOculta) } }
    Component { id: cGuardadas; Pagina { titulo: "Redes guardadas"
        Vacio { visible: !p.app.guardadas.length; anchors.horizontalCenter: parent.horizontalCenter; icono: Tema.trazo("wifi"); texto: "No hay redes guardadas"; detalle: "Aparecerán aquí cuando te conectes." }
        Grupo { Repeater { model: p.app.guardadas; Fila { required property var modelData; titulo: modelData.ssid; detalle: modelData.activa ? "Conectado" : modelData.ultima ? "Usada el " + Fecha.corta(Fecha.deSegundos(modelData.ultima)) : ""; flecha: true; onToque: p.app.abrir(cUna, { ruta: modelData.ruta }) } } } } }
    Component { id: cOculta; Pagina { titulo: "Red oculta"
        Campo { id: n; width: parent.width; pista: "Nombre exacto de la red" } Elector { id: el; titulo: "Seguridad"; valor: "psk"; opciones: [["psk", "WPA2"], ["sae", "WPA3"], ["", "Ninguna"]]; onElegido: x => valor = x }
        Campo { id: k; visible: el.valor !== ""; width: parent.width; pista: "Contraseña"; secreto: true }
        Nota { text: "Con una red oculta guardada, el teléfono dice su nombre al buscarla." }
        Boton { width: parent.width; texto: p.app.conexion.estado === "conectando" ? "Conectando" : "Conectar"; enabled: n.valor.trim() && (el.valor === "" || k.valor.length > 7) && p.app.conexion.estado !== "conectando"; onToque: nucleo.orden({ o: "conectar", ssid: n.valor.trim(), clave: el.valor ? k.valor : "", seguridad: el.valor, oculta: true }) } } }
    Component { id: cUna; Pagina { id: u; property string ruta; readonly property var r: p.app.guardadas.find(x => x.ruta === ruta) || ({ ssid: "" }); property var s: null; titulo: r.ssid
        Component.onDestruction: s = null
        Connections { target: nucleo; function onEvento(m) { if (m.t !== "secreto") return; if (m.ok) u.s = m; else u.pedir(m.error + (m.espera ? " Espera " + m.espera + " segundos." : "")) } }
        function pedir(x) { if (!p.app.candado.tipo) { nucleo.orden({ o: "secreto", ruta: ruta, clave: "" }); return } const pin = p.app.candado.tipo === "pin"; p.app.preguntar({ titulo: pin ? "Tu PIN" : "Tu contraseña", texto: x || "Para mostrar la contraseña de esta red.", campo: { pista: pin ? "PIN del teléfono" : "Contraseña del teléfono", secreto: true, clase: pin ? Qt.ImhDigitsOnly : 0 }, aceptar: "Mostrar", hacer: c => nucleo.orden({ o: "secreto", ruta: ruta, clave: c }) }) }
        Grupo { Fila { titulo: "Estado"; fin: u.r.activa ? "Conectado" : "Sin conectar" } Fila { titulo: "Seguridad"; fin: ({ psk: "WPA2", sae: "WPA3", empresa: "Con usuario", wep: "WEP, insegura" })[u.r.seguridad] || "Ninguna" }
            Fila { titulo: "Conectar sin preguntar"; interruptor: true; valor: !!u.r.auto; onToque: nucleo.orden({ o: "auto", ruta: u.ruta, v: !u.r.auto }) } }
        DatosRed { app: p.app; ruta: u.ruta }
        Boton { visible: !u.s; width: parent.width; texto: u.r.seguridad ? "Ver contraseña y código QR" : "Ver código QR"; onToque: u.pedir("") }
        Pieza { visible: !!u.s; width: parent.width; height: cs.height + 36; Column { id: cs; x: 18; y: 18; width: parent.width - 36; spacing: 14
            Codigo { width: Math.min(parent.width, 280); anchors.horizontalCenter: parent.horizontalCenter; filas: u.s ? u.s.qr : [] }
            Texto { width: parent.width; horizontalAlignment: Text.AlignHCenter; text: "Escanéalo con otro teléfono para conectarlo."; t: 16; color: Tema.suave }
            Texto { visible: text; width: parent.width; horizontalAlignment: Text.AlignHCenter; text: u.s ? u.s.clave : ""; t: 22; font.weight: Font.Bold; wrapMode: Text.WrapAnywhere }
            Boton { visible: !!u.s && !!u.s.clave; width: parent.width; texto: "Copiar contraseña"; color: Tema.campo; tinta: Tema.texto; onToque: { sistema.copiar(u.s.clave); p.app.avisar("Copiada") } } } }
        Boton { width: parent.width; texto: "Olvidar esta red"; color: Tema.campo; tinta: Tema.malo; onToque: p.app.preguntar({ titulo: "¿Olvidar " + u.r.ssid + "?", texto: "Para volver a usarla tendrás que escribir su contraseña.", aceptar: "Olvidar", peligro: true, hacer: () => { nucleo.orden({ o: "olvidar", ruta: u.ruta }); p.app.atras() } }) } } }
}
