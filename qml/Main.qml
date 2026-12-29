import QtQuick
import Libilos
import "."
Ventana {
    id: v
    property var red: ({ bt: {} }); property var redes: []; property var guardadas: []; property bool buscando: false; property var conexion: ({}); property var compartida: null
    property var sims: []; property var datos: ({}); property var bat: ({}); property var info: null; property var apps: []; property var fechas: ({}); property var espacio: null; property var sonido: ({ tonos: [] }); property real brillo: 50; property string btPaso: ""; property string btRuta: ""
    property var candado: ({ tipo: "" }); property bool hayNfc: false; property var usb: ({ hay: false, cable: false, v: false, listo: null }); property var android: ({ hay: false })
    function pref(k, d) { const x = Tema.a[k]; return x === undefined || x === null ? d : x }
    function poner(k, x) { const o = {}; o[k] = x; Tema.cargar(Object.assign({}, Tema.a, o)); nucleo.orden({ o: "poner", v: o }) }
    function clave(o) { nucleo.orden({ o: "clave", v: o }) }
    Connections { target: nucleo; function onEvento(m) { switch (m.t) {
        case "red": v.red = m.v; break
        case "nfc": v.hayNfc = m.v; break
        case "usb": v.usb = m; break
        case "android": v.android = m; break
        case "redes": v.redes = m.v; v.buscando = m.buscando; break
        case "guardadas": v.guardadas = m.v; break
        case "conexion": v.conexion = m; if (m.estado === "lista") v.avisar("Conectado a " + m.ssid); break
        case "compartida": v.compartida = m; break
        case "sim": v.sims = m.v; v.datos = m.datos || {}; break
        case "bateria": v.bat = m.v; break
        case "info": v.info = m.v; break
        case "apps": v.apps = m.v; break
        case "fecha": v.fechas = m; break
        case "espacio": v.espacio = m; break
        case "liberado": v.avisar(m.b > 100000 ? "Se liberaron " + Fecha.tamano(m.b) + "." : "No había archivos temporales que borrar."); break
        case "sonido": v.sonido = m; break
        case "pantalla": if (m.brillo !== null && m.brillo !== undefined) v.brillo = m.brillo; break
        case "clave": v.candado = m.v; break
        case "bt_paso": v.btRuta = m.ruta; v.btPaso = m.v; break
        case "bt_pregunta": v.preguntar({ titulo: "Vincular " + (m.nombre || "aparato"), texto: m.codigo ? "¿Ves este número en el otro aparato?\n\n" + m.codigo : "¿Permitir que se conecte a este teléfono?", aceptar: m.codigo ? "Coincide" : "Permitir", hacer: () => nucleo.orden({ o: "bt_responder", v: true }), cancela: () => nucleo.orden({ o: "bt_responder", v: false }) }); break
        case "bt_teclea": v.preguntar({ titulo: m.nombre, texto: "Escribe este código en el aparato y pulsa Entrar:\n\n" + m.codigo, opciones: [{ n: "Entendido" }] }); break
    } } }
    readonly property var secciones: [
        [["wifi", "Wi-Fi", Tema.trazo("wifi"), "redes internet contraseña qr", cWifi, () => !v.red.hay ? "" : v.red.wifi ? v.red.ssid || "Sin conectar" : "Apagado"], ["bluetooth", "Bluetooth", Tema.trazo("bt"), "audifonos reloj vincular", cBt, () => !v.red.bt.hay ? "" : v.red.bt.v ? "Encendido" : "Apagado"],
         ["sim", "SIM y datos móviles", Tema.trazo("datos"), "operador apn roaming itinerancia pin", cSim, () => v.sims.length && v.sims[0].operador || ""], ["compartir", "Compartir red", "M12 13.5a1.5 1.5 0 1 0 0-3 1.500 1.500 0 0 0 0 3zM8.5 15.500a5 5 0 1 1 7 0M5.800 18.200a8.800 8.800 0 1 1 12.400 0", "punto de acceso hotspot", cComp, () => v.red.compartiendo ? "Encendido" : ""],
         ...(v.hayNfc ? [["nfc", "NFC", Iconos.nfc, "etiquetas tarjetas acercar", cNfc, () => v.pref("nfc", false) ? "Encendido" : "Apagado"]] : []),
         ...(v.hayUsb ? [["usb", "Cable USB", "M9 3v5M15 3v5M7 8h10v3a5 5 0 0 1-10 0zM12 16v5", "computadora pc mac windows archivos mtp transferir pasar", cUsb]] : [])],
        [["pantalla", "Pantalla", Tema.trazo("Pantalla"), "brillo reposo luz calida", cPant], ["sonido", "Sonido y vibración", Tema.trazo("Sonido y vibración"), "volumen tono timbre", cSon], ["bateria", "Batería", Tema.trazo("Batería"), "carga vida uso ahorro", cBat, () => v.bat.nivel !== undefined && v.bat.nivel !== null ? v.bat.nivel + " %" : ""]],
        [["apariencia", "Apariencia", Tema.trazo("Apariencia"), "tema color fondo oscuro iconos", cApa], ["inicio", "Inicio y panel", Iconos.rejilla, "recientes bloqueo reloj atajos widgets", cIni], ["accesibilidad", "Accesibilidad", Iconos.persona, "letra texto contraste", cAcc]],
        [["bloqueo", "Bloqueo y seguridad", Tema.trazo("Bloqueo y seguridad"), "pin contraseña", cBlo], ["avisos", "Notificaciones", Tema.trazo("Notificaciones"), "avisos no molestar", cAvi], ["privacidad", "Privacidad", Iconos.ojo, "permisos ubicacion camara microfono", cPri]],
        [["apps", "Apps", Tema.trazo("Todas las apps"), "permisos espacio memoria procesador procesos abiertas consumo cerrar", cApps],
         ...(v.hayAndroid ? [["android", "Apps Android", Iconos.rejilla, "android apk droidloom permisos carpeta", cAnd, () => v.android.estado === "activo" ? "Activo" : "Detenido"]] : []),
         ["almacenamiento", "Almacenamiento", Iconos.archivo, "espacio liberar", cEsp], ["copias", "Copias de seguridad", Iconos.recargar, "respaldo restaurar", cCop], ["actualizar", "Actualizaciones", Iconos.bajar, "version sistema", cAct]],
        [["fecha", "Fecha y hora", Iconos.reloj, "zona horaria", cFec], ["idioma", "Idioma y teclado", Iconos.mundo, "region lengua", cIdi], ["informacion", "Información del teléfono", Iconos.info, "modelo procesador camara kernel memoria", cInf]]]
    // «T:WPA;S:nombre;P:clave;H:true;;» con «\\» como escape. Nunca se conecta sin preguntar.
    function deQr(t) { const c = {}; let a = ""; const mete = () => { const k = a.replace(/^\s+/, ""); if (k[1] === ":") c[k[0].toUpperCase()] = k.slice(2); a = "" }
        for (let i = 0; i < t.length; i++) { if (t[i] === "\\") a += t[++i] || ""; else if (t[i] === ";") mete(); else a += t[i] }
        mete(); if (!c.S) { avisar("Ese código no trae una red válida."); return }
        const w = (c.T || "").toUpperCase(), s = w === "WEP" ? "wep" : w.includes("EAP") || c.E ? "empresa" : w === "NOPASS" || (!w && !c.P) ? "" : w === "SAE" || w === "WPA3" ? "sae" : "psk"
        abrir(cWifi); if ((s === "psk" || s === "sae") && !c.P) { avisar("El código no trae la contraseña de " + c.S + "."); return }
        preguntar({ titulo: "¿Conectarse a " + c.S + "?", texto: (s ? "La contraseña viene en el código." : "La red no tiene contraseña: otras personas podrían ver lo que envíes.") + (red.wifi === false ? " Se encenderá el Wi-Fi." : ""), aceptar: "Conectar", hacer: () => { avisar("Conectando a " + c.S); nucleo.orden({ o: "conectar", ssid: c.S, clave: s ? c.P || "" : "", seguridad: s, oculta: (c.H || "").toLowerCase() === "true" }) } }) }
    function ir(k) {
        if (!k) return
        if (k === "bienvenida") { if (!saluda) { saluda = true; pila0() } return }
        if (k === "procesos") { abrir(cProc); return }
        if (k === "usb") { abrir(cUsb); return }
        if (k === "android") { abrir(cAnd); return }
        if (k === "nfc") { abrir(cNfc); return }
        if (k.startsWith("app=")) { abrir(cUna, { ide: k.slice(4) }); nucleo.orden({ o: "app_info", id: k.slice(4) }); return }
        if (/^wifi:/i.test(k)) { deQr(k.slice(5)); return }
        for (const g of secciones) for (const s of g) if (s[0] === k) { abrir(s[4]); return }
    }
    // La Shell puede pedirla otra vez si la app ya estaba abierta: no se apila dos veces.
    property bool saluda: false
    function pila0() { abrir(cBien) }
    Component { id: cBien; Bienvenida { app: v } }
    Component { id: cWifi; Wifi { app: v } } Component { id: cBt; Bluetooth { app: v } } Component { id: cSim; Sim { app: v } } Component { id: cComp; Compartir { app: v } } Component { id: cNfc; Nfc { app: v } }
    Component { id: cPant; Pantalla { app: v } } Component { id: cSon; Sonido { app: v } } Component { id: cBat; Bateria { app: v } }
    Component { id: cApa; Apariencia { app: v } } Component { id: cIni; Inicial { app: v } } Component { id: cAcc; Accesibilidad { app: v } }
    Component { id: cBlo; Bloqueo { app: v } } Component { id: cAvi; Avisos { app: v } } Component { id: cPri; Privacidad { app: v } }
    // Aparte: `usb` cambia seguido y rehacer el índice cada vez no hace falta.
    readonly property bool hayUsb: !!usb.hay
    readonly property bool hayAndroid: !!android.hay
    Component { id: cUsb; Usb { app: v } }
    Component { id: cAnd; Android { app: v } }
    Component { id: cProc; Procesos { app: v } }
    function verProcesos() { abrir(cProc, { todos: true }) }
    Component { id: cApps; Apps { app: v } } Component { id: cUna; UnaApp { app: v } } Component { id: cEsp; Espacio { app: v } } Component { id: cCop; Copias { app: v } } Component { id: cAct; Actualizar { app: v } }
    Component { id: cFec; Hora { app: v } } Component { id: cIdi; Idioma { app: v } } Component { id: cInf; Informacion { app: v } }
    Component.onCompleted: { nucleo.orden({ o: "sim" }); nucleo.orden({ o: "bateria" }); nucleo.orden({ o: "apps" }); nucleo.orden({ o: "android" }); clave({ o: "estado" }); ir(sistema.argumentos[0]) }
    Connections { target: sistema; function onAbierta(a) { v.ir(a[0]) } }
    function llano(x) { return x.normalize("NFD").replace(/[\u0300-\u036f]/g, "").toLowerCase() }
    inicial: Component { Pagina { id: p; titulo: "Ajustes"
        readonly property string q: v.llano(busca.valor.trim())
        Campo { id: busca; width: parent.width; pista: "Buscar en Ajustes"; icono: Iconos.buscar }
        Repeater { model: v.secciones; Grupo { id: g; required property var modelData; visible: modelData.some(s => !p.q || v.llano(s[1] + " " + s[3]).includes(p.q))
            Repeater { model: g.modelData; Fila { required property var modelData; visible: !p.q || v.llano(modelData[1] + " " + modelData[3]).includes(p.q); height: visible ? 62 * Math.max(1, Tema.escala * 0.9) : 0; titulo: modelData[1]; icono: modelData[2]; fin: modelData[5] ? modelData[5]() : ""; flecha: true; onToque: v.ir(modelData[0]) } } } }
        Texto { visible: p.q && !v.secciones.some(g => g.some(s => v.llano(s[1] + " " + s[3]).includes(p.q))); width: parent.width; text: "Ningún ajuste coincide."; color: Tema.suave } } }
}
