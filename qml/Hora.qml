import QtQuick
import Libilos
Pagina { id: p; property var app; titulo: "Fecha y hora"; readonly property var f: app.fechas; property var ahora: new Date(); Component.onCompleted: nucleo.orden({ o: "fecha" })
    Timer { interval: 1000; repeat: true; running: true; onTriggered: p.ahora = new Date() }
    Texto { text: Fecha.hora(p.ahora); t: 54; font.weight: Font.Bold } Texto { text: Fecha.mayus(Fecha.dia(p.ahora)); t: 18; color: Tema.suave }
    // Con el ajuste automático encendido no se pueden cambiar: se ofrece apagarlo.
    function aMano(hacer) { if (!f.auto) { hacer(); return } app.preguntar({ titulo: "¿Ponerla a mano?", texto: "La fecha y la hora dejarán de ajustarse por Internet.", aceptar: "A mano", hacer: () => { nucleo.orden({ o: "hora_auto", v: false }); hacer() } }) }
    function guardar(d) { nucleo.orden({ o: "hora", v: Math.round(d.getTime() / 1000) }); app.atras() }
    Grupo { Fila { titulo: "Fecha y hora automáticas"; detalle: p.f.auto ? (p.f.ajustada ? "Ajustadas por Internet" : "Se ajustarán al conectarse") : "Puestas a mano"; interruptor: true; valor: !!p.f.auto; onToque: nucleo.orden({ o: "hora_auto", v: !p.f.auto }) } }
    Grupo { Fila { titulo: "Fecha"; fin: p.ahora.getDate() + " " + Fecha.meses[p.ahora.getMonth()].slice(0, 3) + " " + p.ahora.getFullYear(); flecha: true; onToque: p.aMano(() => p.app.abrir(cDia)) }
        Fila { titulo: "Hora"; fin: Fecha.hora(p.ahora); flecha: true; onToque: p.aMano(() => p.app.abrir(cHora)) } }
    Grupo {
        Fila { titulo: "Zona horaria"; fin: (p.f.zona || "").split("/").pop().replace(/_/g, " "); flecha: true; onToque: p.app.abrir(cZona) } Fila { titulo: "Formato de 12 horas"; interruptor: true; valor: Tema.h12; onToque: p.app.poner("h12", valor ? "no" : "si") } }
    Component { id: cHora; Pagina { id: h; titulo: "Hora"; readonly property var ya: new Date(); ElegirHora { id: eh; hora: h.ya.getHours(); minuto: h.ya.getMinutes() }
        Boton { width: parent.width; texto: "Guardar"; onToque: { const d = new Date(); d.setHours(eh.hora, eh.minuto, 0, 0); p.guardar(d) } } } }
    Component { id: cDia; Pagina { id: q; titulo: "Fecha"; readonly property var ya: new Date(); readonly property int base: 2025
        Row { anchors.horizontalCenter: parent.horizontalCenter; spacing: 8
            Rueda { id: rd; nombre: "Día"; cuantos: 31; valor: q.ya.getDate() - 1; texto: i => String(i + 1) } Rueda { id: rm; nombre: "Mes"; width: Tema.f(34) * 2.6; cuantos: 12; valor: q.ya.getMonth(); texto: i => Fecha.meses[i].slice(0, 3) } Rueda { id: ra; nombre: "Año"; width: Tema.f(34) * 2.8; cuantos: 30; valor: Math.max(0, Math.min(29, q.ya.getFullYear() - q.base)); texto: i => String(q.base + i) } }
        // Un 31 en un mes más corto pasa al último día.
        Boton { width: parent.width; texto: "Guardar"; onToque: { const d = new Date(), y = q.base + ra.valor; d.setFullYear(y, rm.valor, Math.min(rd.valor + 1, new Date(y, rm.valor + 1, 0).getDate())); p.guardar(d) } } } }
    Component { id: cZona; Pagina { id: z; titulo: "Zona horaria"; libre: true; property var l: []; Component.onCompleted: nucleo.orden({ o: "zonas" }); Connections { target: nucleo; function onEvento(m) { if (m.t === "zonas") z.l = m.v } }
        cuerpo: [Campo { id: q; x: 16; width: parent.width - 32; pista: "Buscar ciudad"; icono: Iconos.buscar }, ListView { anchors { top: q.bottom; topMargin: 10; bottom: parent.bottom; left: parent.left; right: parent.right } clip: true; boundsBehavior: Flickable.StopAtBounds; model: z.l.filter(x => p.app.llano(x.replace(/_/g, " ")).includes(p.app.llano(q.valor.trim())))
            delegate: Fila { required property string modelData; width: ListView.view.width; titulo: modelData.split("/").pop().replace(/_/g, " "); detalle: modelData.split("/").slice(0, -1).join(", ").replace(/_/g, " "); fin: modelData === p.f.zona ? "✓" : ""; onToque: { nucleo.orden({ o: "zona", v: modelData }); p.app.atras() } } }] } }
}
