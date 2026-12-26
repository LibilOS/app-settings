import QtQuick
import Libilos
Pagina { id: p; property var app; titulo: "Copias de seguridad"; property var l: []; property string fase: ""
    Component.onCompleted: nucleo.orden({ o: "copias" })
    Connections { target: nucleo; function onEvento(m) { if (m.t === "copias") p.l = m.v; else if (m.t === "copia_fase") p.fase = m.v; else if (m.t === "aviso") p.fase = "" } }
    Texto { width: parent.width; text: "Guarda contactos, mensajes, notas, calendario, alarmas, grabaciones de voz y ajustes en un archivo cifrado con una contraseña." }
    Boton { width: parent.width; enabled: !p.fase; texto: p.fase || "Crear una copia"; onToque: p.app.preguntar({ titulo: "Contraseña de la copia", texto: "Sin ella no se puede recuperar. No es la del teléfono.", campo: { pista: "Ocho caracteres o más", secreto: true }, aceptar: "Continuar", hacer: a => { if (a.length < 8) { p.app.avisar("Usa al menos ocho caracteres."); return } p.app.preguntar({ titulo: "Repite la contraseña", campo: { pista: "Contraseña", secreto: true }, aceptar: "Crear", hacer: b => { if (a === b) nucleo.orden({ o: "copia_crear", clave: a }); else p.app.avisar("Las contraseñas no coinciden.") } }) } }) }
    Rotulo { visible: p.l.length > 0; text: "En este teléfono" }
    Grupo { Repeater { model: p.l; Fila { required property var modelData; readonly property var cuando: Fecha.deSegundos(modelData.hora); titulo: Fecha.mayus(Fecha.dia(cuando)) + ", " + Fecha.hora(cuando); detalle: Fecha.tamano(modelData.b); icono: Iconos.archivo; flecha: true; onToque: p.app.preguntar({ titulo: modelData.nombre, opciones: [
        { n: "Compartir", d: "Cópiala fuera del teléfono: si se pierde, la copia también", i: Iconos.compartir, f: () => p.app.compartir({ archivos: [modelData.ruta], tipo: "application/octet-stream" }) },
        { n: "Restaurar", i: Iconos.deshacer, f: () => p.app.preguntar({ titulo: "¿Restaurar esta copia?", texto: "Sustituye tus datos actuales por los de la copia. Antes se guarda una copia de lo que tienes ahora con la misma contraseña.", campo: { pista: "Contraseña de la copia", secreto: true }, aceptar: "Restaurar", peligro: true, hacer: k => nucleo.orden({ o: "copia_restaurar", ruta: modelData.ruta, clave: k }) }) },
        { n: "Eliminar", i: Iconos.borrar, f: () => p.app.preguntar({ titulo: "¿Eliminar esta copia?", texto: "No se puede deshacer.", aceptar: "Eliminar", peligro: true, hacer: () => nucleo.orden({ o: "copia_borrar", ruta: modelData.ruta }) }) }] }) } } }
    Nota { text: "Las fotos, videos y música no se incluyen por su tamaño." }
}
