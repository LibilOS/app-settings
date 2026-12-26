import QtQuick
import Libilos
Pagina { id: p; property var app; titulo: "Batería"
    readonly property var b: app.bat; readonly property var h: b.historia || ({}); readonly property var puntos: h.puntos || []; readonly property var usos: h.apps || []
    Timer { interval: 5000; repeat: true; running: p.visible; triggeredOnStart: true; onTriggered: nucleo.orden({ o: "bateria" }) }
    readonly property bool carga: b.estado === "Charging"
    Vacio { visible: p.b.hay === false; anchors.horizontalCenter: parent.horizontalCenter; icono: Tema.trazo("Batería"); texto: "Este equipo no tiene batería" }
    Pieza { visible: p.b.hay === true; width: parent.width; height: cn.height + 40; r: 32; Column { id: cn; x: 20; y: 20; width: parent.width - 40; spacing: 10
        Texto { text: (p.b.nivel || 0) + " %"; t: 54; font.weight: Font.Bold }
        Item { width: parent.width; height: 22; Pieza { anchors.fill: parent; r: 9; color: Tema.campo } Pieza { height: 22; r: 9; border.width: 0; width: Math.max(22, parent.width * (p.b.nivel || 0) / 100); color: (p.b.nivel || 0) <= 15 && !p.carga ? Tema.parar : p.carga ? Tema.seguir : Tema.encendido } }
        Texto { width: parent.width; t: 17; text: p.carga ? "Cargando" : p.b.estado === "Full" ? "Carga completa" : p.b.enchufe ? "Conectado, pero sin cargar" : "En uso" } } }
    Grupo { visible: p.b.hay === true; Fila { titulo: "Ahorro de batería"; detalle: "Baja el brillo, apaga antes la pantalla y reduce animaciones"; interruptor: true; valor: !!p.app.pref("ahorro", false); onToque: p.app.poner("ahorro", !valor) } }
    Rotulo { visible: p.puntos.length > 1; text: "Últimas 24 horas" }
    Pieza { visible: p.puntos.length > 1; width: parent.width; height: 210
        Canvas { id: g; anchors { fill: parent; margins: 18; bottomMargin: 40; rightMargin: 52 } readonly property var d: p.puntos; readonly property color c: Tema.encendido; readonly property color s: Tema.borde; readonly property color k: Tema.seguir
            onDChanged: requestPaint(); onCChanged: requestPaint(); onWidthChanged: requestPaint()
            onPaint: { const c = getContext("2d"), fin = Date.now() / 1000, x = t => width * (1 - (fin - t) / 86400), y = n => height * (1 - n / 100); c.clearRect(0, 0, width, height); c.strokeStyle = g.s; c.globalAlpha = 0.5; c.lineWidth = 1; [0, 50, 100].forEach(n => { c.beginPath(); c.moveTo(0, y(n)); c.lineTo(width, y(n)); c.stroke() }); c.globalAlpha = 1; c.lineWidth = 3; c.lineJoin = "round"
                for (let i = 1; i < d.length; i++) { if (d[i][0] - d[i - 1][0] > 1800) continue; c.strokeStyle = d[i][2] ? g.k : g.c; c.beginPath(); c.moveTo(x(d[i - 1][0]), y(d[i - 1][1])); c.lineTo(x(d[i][0]), y(d[i][1])); c.stroke() } } }
        Repeater { model: [100, 50, 0]; Texto { required property int modelData; required property int index; anchors.right: parent.right; anchors.rightMargin: 10; y: 18 + index * g.height / 2 - height / 2; text: modelData + " %"; t: 14; color: Tema.suave } }
        Texto { x: 18; anchors.bottom: parent.bottom; anchors.bottomMargin: 12; text: "Ayer"; t: 14; color: Tema.suave } Texto { x: g.x + g.width - width; anchors.bottom: parent.bottom; anchors.bottomMargin: 12; text: "Ahora"; t: 14; color: Tema.suave } }
    Nota { visible: p.b.hay === true && p.puntos.length < 2; text: "La gráfica aparecerá después de unos minutos de uso." }
    Rotulo { visible: p.usos.length > 0; text: "Uso por app desde ayer" }
    Grupo { visible: p.usos.length > 0; Repeater { model: p.usos.slice(0, 8); Item { id: fu; required property var modelData; width: parent.width; height: 62
        Texto { x: 18; y: 10; width: parent.width - 110; text: modelData[0]; t: 17; font.weight: Font.DemiBold; maximumLineCount: 1; elide: Text.ElideRight } Texto { anchors { right: parent.right; rightMargin: 18 } y: 10; text: Math.max(1, Math.round(modelData[1])) + " %"; t: 17 }
        Rectangle { x: 18; y: 44; width: parent.width - 36; height: 6; radius: 3; color: Tema.campo; Rectangle { height: 6; radius: 3; color: Tema.encendido; width: Math.max(6, parent.width * fu.modelData[1] / 100) } } } } }
    Nota { visible: p.usos.length > 0; text: "Es el tiempo de procesador que usó cada app, no una medida exacta de energía." }
    Rotulo { visible: p.b.hay === true; text: "Estado" }
    Grupo { visible: p.b.hay === true
        Fila { visible: !!p.b.vida; height: visible ? 78 : 0; titulo: "Vida de la batería"; detalle: p.b.vida >= 80 ? "En buen estado" : "Carga menos que cuando era nueva"; fin: (p.b.vida || 0) + " %" }
        Fila { visible: !!p.b.capacidad; height: visible ? 66 : 0; titulo: "Capacidad actual"; fin: Math.round(p.b.capacidad || 0) + " mAh" } Fila { visible: !!p.b.fabrica; height: visible ? 66 : 0; titulo: "Capacidad de fábrica"; fin: Math.round(p.b.fabrica || 0) + " mAh" }
        Fila { visible: !!p.b.ciclos; height: visible ? 66 : 0; titulo: "Ciclos de carga"; fin: String(p.b.ciclos || "") } Fila { visible: !!p.b.temp; height: visible ? 66 : 0; titulo: "Temperatura"; fin: Number(p.b.temp || 0).toFixed(1) + " °C" }
        Fila { visible: !!p.b.voltaje; height: visible ? 66 : 0; titulo: "Voltaje"; fin: Number(p.b.voltaje || 0).toFixed(2) + " V" } Fila { visible: !!p.b.tecnologia; height: visible ? 66 : 0; titulo: "Tipo"; fin: p.b.tecnologia || "" } }
}
