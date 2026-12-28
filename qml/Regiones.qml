import QtQuick
import Libilos
// Idiomas instalados en el sistema. Los usan las apps que no son de LibilOS.
Grupo { id: g; property var app
    readonly property var nombres: ({ es_MX: "Español de México", es_ES: "Español de España", es_AR: "Español de Argentina", es_CO: "Español de Colombia", es_US: "Español de Estados Unidos", en_US: "Inglés de Estados Unidos" })
    Repeater { model: g.app.fechas.idiomas || []; Fila { required property string modelData; titulo: g.nombres[modelData.split(".")[0]] || modelData; fin: g.app.fechas.idioma === modelData ? "✓" : ""; onToque: if (g.app.fechas.idioma !== modelData) nucleo.orden({ o: "idioma", v: modelData }) } } }
