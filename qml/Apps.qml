import QtQuick
import Libilos
Pagina { id: p; property var app; titulo: "Apps"; Component.onCompleted: nucleo.orden({ o: "apps" })
    Grupo { Fila { titulo: "En uso ahora"; detalle: "Apps y procesos abiertos, con su memoria y procesador"; icono: Tema.trazo("Todas las apps"); flecha: true; onToque: p.app.ir("procesos") } }
    Campo { id: q; width: parent.width; pista: "Buscar una app"; icono: Iconos.buscar }
    Grupo { Repeater { model: p.app.apps.filter(a => p.app.llano(a.nombre).includes(p.app.llano(q.valor))); Fila { required property var modelData; titulo: modelData.nombre; icono: modelData.trazo || Tema.trazo("Todas las apps"); flecha: true; onToque: p.app.ir("app=" + modelData.id) } } }
}
