import QtQuick
import Libilos
Pagina { id: p; property var app; titulo: "Bloqueo y seguridad"
    readonly property string tc: app.candado.tipo || ""
    Component.onCompleted: app.clave({ o: "estado" })
    alVolver: () => app.clave({ o: "estado" })
    Texto { width: parent.width; text: p.tc ? "Se pide al encender el teléfono, al apagar la pantalla y tras el tiempo de reposo. Puedes contestar llamadas y apagar alarmas sin desbloquear." : "El teléfono no tiene bloqueo: cualquiera que lo tome puede usarlo. Elige un PIN o una contraseña." }
    Grupo { visible: !!p.tc; Fila { titulo: "Bloqueo"; fin: p.tc === "pin" ? "PIN" : "Contraseña"; icono: Iconos.candado } Fila { titulo: p.tc === "pin" ? "Cambiar el PIN" : "Cambiar la contraseña"; flecha: true; onToque: p.app.abrir(cClave, { tipo: p.tc }) }
        Fila { titulo: p.tc === "pin" ? "Usar contraseña" : "Usar PIN"; detalle: "Sustituye al actual"; flecha: true; onToque: p.app.abrir(cClave, { tipo: p.tc === "pin" ? "clave" : "pin" }) } Fila { titulo: "Quitar el bloqueo"; flecha: true; onToque: p.app.abrir(cClave, { tipo: p.tc, quitar: true }) } }
    Boton { visible: !p.tc; width: parent.width; texto: "Crear un PIN"; onToque: p.app.abrir(cClave, { tipo: "pin" }) } Boton { visible: !p.tc; width: parent.width; texto: "Usar contraseña"; color: Tema.campo; tinta: Tema.texto; onToque: p.app.abrir(cClave, { tipo: "clave" }) }
    Elector { titulo: "Notificaciones con el teléfono bloqueado"; valor: p.app.pref("avisos", "app"); opciones: [["todo", "Todo"], ["app", "Solo la app"], ["cuenta", "Cuántas"]]; onElegido: x => p.app.poner("avisos", x) }
    Nota { text: ({ todo: "Cualquiera podrá leer tus mensajes sin desbloquear.", app: "Se ve qué app avisa, sin su contenido.", cuenta: "Solo se ve cuántas hay." })[p.app.pref("avisos", "app")] }
    Nota { text: p.app.candado.cifrado !== "abierto" ? "El bloqueo protege la pantalla. Los datos guardados no están cifrados en esta instalación." : p.tc ? "Tus datos están cifrados y solo se abren con tu " + (p.tc === "pin" ? "PIN. Una contraseña larga protege mucho más." : "contraseña.") + " Sin esa clave no hay forma de recuperarlos." : "Tus datos están cifrados, pero sin PIN ni contraseña cualquiera puede abrirlos." }
    Component { id: cClave; Clave { app: p.app } }
}
