import QtQuick
import Libilos
import "."
// Lo que dice la red móvil, y elegir a mano a qué operador conectarse.
Pagina { id: p; property var app; property int indice: 0; titulo: "Operador"
    readonly property var s: app.sims[indice] || ({ modos: [], ocupadas: [] }); readonly property var con: s.conexion || ({})
    readonly property string elegida: app.pref("simRed", ""); property var redes: []; property string busca: ""; property string aplica: ""; property bool completa: false
    function registra(c) { aplica = c || "auto"; nucleo.orden({ o: "registrar", ruta: s.ruta, codigo: c }) }
    function codigo(c) { return c ? c.slice(0, 3) + " " + c.slice(3) : "" }
    Connections { target: nucleo; function onEvento(m) {
        if (m.t === "operadores") { p.busca = m.estado === "lista" ? "" : m.estado; p.redes = m.v; if (m.estado === "error") { p.busca = ""; p.app.preguntar({ titulo: "No se pudo buscar", texto: m.motivo, opciones: [{ n: "Entendido" }] }) } else if (m.estado === "lista" && !m.v.length) p.app.avisar("No se encontró ninguna red.") }
        else if (m.t === "registro" && m.estado !== "aplicando") { p.aplica = ""; const bien = m.estado === "lista", c = p.completa; p.completa = false; p.app.poner("simRed", bien ? m.codigo : ""); p.redes = []
            if (!bien) p.app.preguntar({ titulo: "Red móvil", texto: m.motivo, opciones: [{ n: "Entendido" }] }); else p.app.avisar(c ? "Configuración automática" : m.codigo ? "Conectado a la red elegida" : "Red automática") } } }
    readonly property var filas: [["Red", s.red || s.operador || ""], ["Código de la red", codigo(s.codigo)], ["Conexión", s.tec ? s.tec + ", señal " + s.senal + " %" : "Sin señal"], ["Estado", [1, 6, 9].includes(s.registro) ? "En la red de tu operador" : [5, 7, 10].includes(s.registro) ? "En itinerancia" : s.registro === 2 ? "Buscando red" : s.registro === 3 ? "La red rechazó la SIM" : "Sin red"],
        ["Llamadas por 4G (VoLTE)", s.volte ? "Listas" : "No disponibles ahora"], ["APN en uso", con.apn || ""], ["Dirección IP móvil", con.ip || ""]].filter(f => f[1])
    Grupo { Repeater { model: p.filas; Fila { required property var modelData; titulo: modelData[0]; detalle: modelData[1] } } }
    Rotulo { text: "Elegir la red" }
    Grupo { Fila { titulo: "Elegir automáticamente"; detalle: p.aplica === "auto" ? "Cambiando" : p.elegida ? "Apagado. Red fija: " + p.codigo(p.elegida) : "Recomendado"; interruptor: true; valor: !p.elegida; onToque: { if (p.aplica || p.busca) return; if (p.elegida) p.registra(""); else buscar.toque() } }
        Fila { id: buscar; titulo: p.busca ? "Buscando redes" : "Buscar redes"; detalle: p.busca ? "Puede tardar dos minutos" : "Para elegir una a mano"; icono: Iconos.buscar; flecha: !p.busca; onToque: if (!p.busca && !p.aplica) p.app.preguntar({ titulo: "¿Buscar redes?", texto: "Puede tardar dos minutos. Mientras tanto podrías quedarte sin datos y no recibir llamadas.", aceptar: "Buscar", hacer: () => nucleo.orden({ o: "operadores", ruta: p.s.ruta }) }) } }
    Grupo { visible: p.redes.length > 0; Repeater { model: p.redes; Fila { required property var modelData; titulo: modelData.nombre; detalle: p.aplica === modelData.codigo ? "Conectando" : (modelData.prohibida ? "No admite tu SIM" : modelData.actual ? "En uso" : "Disponible") + (modelData.tec ? " · " + modelData.tec : ""); flecha: !modelData.prohibida
        onToque: if (!p.aplica && !modelData.prohibida) p.app.preguntar({ titulo: "¿Usar solo " + modelData.nombre + "?", texto: "El teléfono no cambiará de red por su cuenta. Donde no llegue, te quedarás sin señal.", aceptar: "Usar", hacer: () => p.registra(modelData.codigo) }) } } }
    Boton { width: parent.width; texto: "Volver a la configuración automática"; color: Tema.campo; tinta: Tema.texto; enabled: !p.aplica && !p.busca
        onToque: p.app.preguntar({ titulo: "¿Volver a la configuración automática?", texto: "Se quitan el APN que hayas escrito y la red fija, y se usan todos los tipos de red. La conexión se cortará un momento.", aceptar: "Restablecer", hacer: () => { p.completa = true; if ((p.app.datos || {}).apn) nucleo.orden({ o: "apn", apn: "", usuario: "", clave: "" }); if (p.s.modos.length && p.s.modo !== p.s.modos[0][0]) nucleo.orden({ o: "sim_red", ruta: p.s.ruta, v: String(p.s.modos[0][0]) }); p.registra("") } }) }
}
