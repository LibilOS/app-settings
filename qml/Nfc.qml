import QtQuick
import Libilos
Pagina { id: p; property var app; titulo: "NFC"
    Grupo { Fila { titulo: "Leer etiquetas NFC"; detalle: "Acerca una etiqueta a la parte trasera, junto a las cámaras"; icono: Iconos.nfc; interruptor: true; valor: !!p.app.pref("nfc", false); onToque: p.app.poner("nfc", !valor) } }
    Nota { text: "Puede leer enlaces, textos, contactos y redes Wi-Fi. LibilOS te muestra lo que trae la etiqueta y no abre nada hasta que lo toques.\n\nSolo busca con la pantalla encendida y el teléfono desbloqueado. No guarda lo que lee. Todavía no sirve para pagar." }
}
