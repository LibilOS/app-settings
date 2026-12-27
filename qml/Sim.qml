import QtQuick
import Libilos
Pagina { id: p; property var app; titulo: "SIM y datos móviles"
    readonly property var d: app.datos || ({})
    property var uso: (app.bat.historia || {}).red || ({})
    Timer { interval: 4000; repeat: true; running: p.visible; triggeredOnStart: true; onTriggered: nucleo.orden({ o: "sim" }) }
    readonly property var fases: ({ conectando: "Conectando", conectados: "Conectado", sin_red: "Sin red", viaje: "En itinerancia: activa la opción para usarlos", error: "No se pudo conectar" })
    function pedir(s, que, t, x) { app.preguntar({ titulo: t, texto: x + (s.intentos ? " Quedan " + s.intentos + " intentos." : ""), campo: { pista: "PIN de la SIM", secreto: true, clase: Qt.ImhDigitsOnly }, aceptar: "Continuar", hacer: a => { if (que === "cambiar") app.preguntar({ titulo: "PIN nuevo", campo: { pista: "De 4 a 8 números", secreto: true, clase: Qt.ImhDigitsOnly }, aceptar: "Cambiar", hacer: b => nucleo.orden({ o: "sim_pin", ruta: s.sim, que: que, pin: a, nuevo: b }) }); else nucleo.orden({ o: "sim_pin", ruta: s.sim, que: que, pin: a, nuevo: "" }) } }) }
    Vacio { visible: !p.app.sims.length; anchors.horizontalCenter: parent.horizontalCenter; icono: "M7 3h7l4 4v14H7zM10 12h5v5h-5z"; texto: "No se encontró el módem"; detalle: "Puede tardar un minuto después de encender el teléfono." }
    Repeater { model: p.app.sims; Column { id: c; required property var modelData; required property int index; readonly property var s: modelData; width: parent.width; spacing: 14
        Pieza { width: parent.width; height: cc.height + 36; Column { id: cc; x: 18; y: 18; width: parent.width - 36; spacing: 4
            Texto { width: parent.width; text: !c.s.hay ? "Sin SIM" : p.app.pref("simNombre" + c.index, "") || c.s.operador || "SIM"; t: 24; font.weight: Font.Bold }
            Texto { visible: text; text: c.s.numero || ""; t: 17 }
            Texto { width: parent.width; t: 16; color: Tema.suave; text: !c.s.hay ? "Coloca una SIM y espera un momento." : (c.s.tec ? c.s.tec + ", señal " + c.s.senal + " %" : "Sin señal") + ([5, 7, 10].includes(c.s.registro) ? ", en itinerancia" : "") } } }
        Boton { visible: c.s.pide_pin; width: parent.width; texto: "Escribir el PIN de la SIM"; onToque: p.pedir(c.s, "entrar", "PIN de la SIM", "La SIM está protegida.") }
        Texto { visible: c.s.pide_puk; width: parent.width; color: Tema.malo; text: "La SIM quedó bloqueada. Pide el código PUK a tu operador y escríbelo en otro teléfono." }
        Grupo { visible: c.s.hay
            Fila { titulo: "Nombre de esta SIM"; fin: p.app.pref("simNombre" + c.index, ""); flecha: true; onToque: p.app.preguntar({ titulo: "Nombre de la SIM", campo: { valor: p.app.pref("simNombre" + c.index, ""), pista: "Personal, Trabajo…" }, aceptar: "Guardar", hacer: x => p.app.poner("simNombre" + c.index, x.trim()) }) }
            Fila { titulo: "Operador"; detalle: "Datos de la red y elección manual"; fin: c.s.operador || "Desconocido"; flecha: true; onToque: p.app.abrir(cOpe, { indice: c.index }) }
            Fila { titulo: "Tipo de red"; fin: c.s.modo_nombre; flecha: true; onToque: p.app.preguntar({ titulo: "Tipo de red", texto: "Las llamadas de este teléfono usan 4G. Sin 4G podrías no recibirlas.", opciones: c.s.modos.map(m => ({ n: m[1], si: m[0] === c.s.modo, f: () => nucleo.orden({ o: "sim_red", ruta: c.s.ruta, v: String(m[0]) }) })) }) }
            Fila { titulo: "Pedir PIN de la SIM al encender"; interruptor: true; valor: c.s.con_pin; onToque: p.pedir(c.s, c.s.con_pin ? "no_pedir" : "pedir", "PIN de la SIM", "Es el que te dio tu operador, no el del teléfono.") }
            Fila { visible: c.s.con_pin; height: visible ? 66 : 0; titulo: "Cambiar el PIN de la SIM"; flecha: true; onToque: p.pedir(c.s, "cambiar", "PIN actual de la SIM", "") } }
        Elector { visible: c.s.ocupadas.length > 1; titulo: "SIM en uso"; valor: c.s.ranura; opciones: c.s.ocupadas.map(n => [n, "Ranura " + n]); onElegido: n => { if (n !== c.s.ranura) p.app.preguntar({ titulo: "¿Usar la SIM de la ranura " + n + "?", texto: "Las llamadas, los mensajes y los datos pasarán a esa SIM. Puedes quedarte sin señal un minuto.", aceptar: "Cambiar", hacer: () => nucleo.orden({ o: "sim_ranura", ruta: c.s.ruta, v: n }) }) } }
        Nota { visible: c.s.hay && c.s.ranuras > 1; text: c.s.ocupadas.length > 1 ? "Solo una SIM funciona a la vez." : "La SIM está en la ranura " + c.s.ranura + " de " + c.s.ranuras + "." } } }
    Rotulo { visible: p.app.sims.length > 0; text: "Datos móviles" }
    Grupo { visible: p.app.sims.length > 0
        Fila { titulo: "Datos móviles"; detalle: p.d.encendidos ? p.fases[p.d.fase] || "" : "Apagados"; interruptor: true; valor: !!p.d.encendidos; onToque: nucleo.orden({ o: "datos", v: !p.d.encendidos }) }
        Fila { titulo: "Usar datos en itinerancia"; detalle: "Tu operador puede cobrar más fuera de su red"; interruptor: true; valor: !!p.d.viaje; onToque: { if (p.d.viaje) nucleo.orden({ o: "viaje", v: false }); else p.app.preguntar({ titulo: "¿Usar datos en itinerancia?", texto: "Puede costar mucho. Consulta el precio con tu operador.", aceptar: "Permitir", hacer: () => nucleo.orden({ o: "viaje", v: true }) }) } }
        Fila { titulo: "Punto de acceso (APN)"; fin: p.d.apn || "Automático"; flecha: true; onToque: p.app.abrir(cApn) }
        Fila { titulo: "Usados este mes"; fin: Fecha.tamano(p.uso.movil || 0) } }
    Component { id: cOpe; Operador { app: p.app } }
    Component { id: cApn; Pagina { titulo: "Punto de acceso"
        Nota { readonly property var con: p.app.sims.length ? p.app.sims[0].conexion : null; text: "Déjalo vacío para usar el que indica la red. Cámbialo solo si tu operador te lo pide." + (con ? "\n\nEn uso ahora: " + con.apn : "") }
        Campo { id: a; width: parent.width; pista: "APN"; valor: p.d.apn || ""; clase: Qt.ImhNoAutoUppercase | Qt.ImhNoPredictiveText } Campo { id: u; width: parent.width; pista: "Usuario (opcional)"; valor: p.d.usuario || ""; clase: Qt.ImhNoAutoUppercase } Campo { id: k; width: parent.width; pista: "Contraseña (opcional)"; secreto: true }
        Boton { width: parent.width; texto: "Guardar"; onToque: { nucleo.orden({ o: "apn", apn: a.valor.trim(), usuario: u.valor.trim(), clave: k.valor }); p.app.atras() } } } }
}
