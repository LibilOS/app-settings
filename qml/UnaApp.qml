import QtQuick
import Libilos
Pagina { id: p; property var app; property string ide; property var i: ({}); readonly property var a: app.apps.find(x => x.id === ide) || ({ nombre: "App", permisos: [] }); titulo: a.nombre
    Connections { target: nucleo; function onEvento(m) { if (m.t === "app_info" && m.v.id === p.ide) p.i = m.v } }
    readonly property var nombres: ({ ubicacion: "Ubicación", camara: "Cámara", microfono: "Micrófono", contactos: "Contactos", red: "Internet", archivos: "Archivos" })
    Boton { width: parent.width; texto: "Abrir"; onToque: sistema.lanzar(p.ide, []) }
    Grupo { Fila { titulo: "Versión"; fin: p.i.version || "—" } Fila { titulo: "Origen"; fin: p.i.origen || "—" } Fila { titulo: "Tamaño"; fin: typeof p.i.tamano === "number" ? Fecha.tamano(p.i.tamano) : p.i.tamano || "—" } Fila { titulo: "Notificaciones"; fin: ({ si: "Permitidas", callada: "Sin sonido", no: "No permitidas" })[(p.app.pref("avisosApps", ({})))[p.ide] || "si"]; flecha: true; onToque: p.app.ir("avisos") } }
    Rotulo { visible: p.a.permisos.length > 0; text: "Permisos" }
    Grupo { visible: p.a.permisos.length > 0; Repeater { model: p.a.permisos; Fila { required property string modelData; titulo: p.nombres[modelData] || modelData; interruptor: true; valor: !!(p.a.dados && p.a.dados[modelData]); onToque: nucleo.orden({ o: "permiso", id: p.ide, permiso: modelData, v: !valor }) } } }
    Boton { visible: !p.a.propia; width: parent.width; texto: "Quitar en la Tienda"; color: Tema.campo; tinta: Tema.malo; onToque: sistema.lanzar("org.libilos.Tienda.desktop", ["app=" + p.ide]) }
    Nota { visible: !!p.a.propia; text: "Es parte de LibilOS." }
}
