import QtQuick
import Libilos
Pagina { id: p; property var app; titulo: "Cable USB"; property bool espera: false
    readonly property var d: app.usb
    readonly property bool listo: d.v && !!d.listo && !!d.listo.pagina
    Component.onCompleted: nucleo.orden({ o: "usb" })
    Timer { interval: 1500; repeat: true; running: p.visible && p.app.active && !p.espera; onTriggered: nucleo.orden({ o: "usb" }) }
    Timer { id: fin; interval: 25000; onTriggered: p.espera = false }
    Connections { target: p.app; function onUsbChanged() { if (!p.espera) return; if (p.listo || !p.d.v) { p.espera = false; fin.stop() } } }
    Grupo { Fila { titulo: "Pasar archivos"; detalle: p.espera ? "Preparando" : p.listo ? "La computadora puede ver tus archivos" : p.d.cable ? "Deja que la computadora vea tus archivos" : "Conecta el teléfono a la computadora con un cable"; interruptor: true; valor: p.d.v || p.espera
        onToque: { if (p.espera) return; const v = !p.d.v; if (v && p.d.cable) { p.espera = true; fin.restart() } nucleo.orden({ o: "usb_poner", v: v }) } } }
    Rotulo { visible: p.listo; text: "En la computadora" }
    Grupo { visible: p.listo
        Fila { visible: p.listo && p.d.listo.mtp; titulo: "Windows y Linux"; detalle: "Abre el explorador de archivos y busca «LibilOS»"; icono: Iconos.archivo }
        Fila { titulo: "Mac, o cualquier otra"; detalle: "Abre el navegador y escribe esta dirección:\n" + (p.listo ? p.d.listo.pagina : ""); icono: Iconos.mundo } }
    Nota { text: "Se apaga solo al quitar el cable. Mientras está encendido, la computadora puede ver, copiar, cambiar y borrar los archivos de tu carpeta personal: úsalo solo en una que conozcas. No ve lo que guardan las apps en carpetas ocultas." }
}
