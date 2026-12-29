import QtQuick
import Libilos

Pagina {
    id: p
    property var app
    titulo: "Apps Android"
    readonly property var d: app.android || ({})
    readonly property var perm: d.permisos || ({})
    readonly property string est: d.estado || "detenido"
    readonly property bool activo: est === "activo"
    readonly property bool ocupado: !!d.fase && d.fase !== "listo"
    readonly property string casa: d.home || ""

    Component.onCompleted: nucleo.orden({ o: "android" })
    Timer { interval: 2500; repeat: true; running: p.visible && p.app.active; onTriggered: nucleo.orden({ o: "android" }) }

    Grupo {
        Fila {
            titulo: "Estado del entorno"
            fin: p.ocupado ? (d.detalle || "Trabajando…") : p.activo ? "Activo" : est === "iniciando" ? "Iniciando…" : "Detenido"
            detalle: p.activo && d.memoria_mb ? ("En uso ahora: " + d.memoria_mb + " MB de memoria") : "Se inicia automáticamente al abrir una app Android"
        }
    }

    Boton {
        width: parent.width
        enabled: !p.ocupado
        color: p.activo ? Tema.campo : Tema.encendido
        tinta: p.activo ? Tema.texto : Tema.sobreEncendido
        texto: p.ocupado ? (d.detalle || "Espera…") : p.activo ? "Detener entorno Android" : "Iniciar entorno Android"
        onToque: nucleo.orden({ o: p.activo ? "android_detener" : "android_iniciar" })
    }

    Rotulo { text: "Ahorro de batería y memoria" }
    Grupo {
        Fila {
            titulo: "Detener por inactividad"
            fin: d.apagado_minutos === 0 ? "Nunca" : (d.apagado_minutos || 15) + " min"
            detalle: "Apaga Android cuando no haya apps abiertas"
            onToque: p.app.preguntar({
                titulo: "Detener por inactividad",
                opciones: [
                    { n: "15 minutos (recomendado)", f: () => nucleo.orden({ o: "android_config", clave: "apagado_minutos", valor: "15" }) },
                    { n: "30 minutos", f: () => nucleo.orden({ o: "android_config", clave: "apagado_minutos", valor: "30" }) },
                    { n: "60 minutos", f: () => nucleo.orden({ o: "android_config", clave: "apagado_minutos", valor: "60" }) },
                    { n: "Nunca (solo manual)", f: () => nucleo.orden({ o: "android_config", clave: "apagado_minutos", valor: "0" }) }
                ]
            })
        }
    }

    Rotulo { text: "Permisos del entorno Android" }
    Grupo {
        Fila { titulo: "Cámara"; detalle: "Permite usar la cámara del teléfono"; interruptor: true; valor: !!p.perm.camara; onToque: nucleo.orden({ o: "android_permiso", recurso: "camara", v: !p.perm.camara }) }
        Fila { titulo: "Micrófono"; detalle: "Permite grabar audio y hacer llamadas de voz"; interruptor: true; valor: !!p.perm.microfono; onToque: nucleo.orden({ o: "android_permiso", recurso: "microfono", v: !p.perm.microfono }) }
        Fila { titulo: "Ubicación"; detalle: "Comparte la posición del teléfono"; interruptor: true; valor: !!p.perm.ubicacion; onToque: nucleo.orden({ o: "android_permiso", recurso: "ubicacion", v: !p.perm.ubicacion }) }
        Fila { titulo: "Contactos"; detalle: "Comparte tu agenda con el entorno Android"; interruptor: true; valor: !!p.perm.contactos; onToque: nucleo.orden({ o: "android_permiso", recurso: "contactos", v: !p.perm.contactos }) }
        Fila { titulo: "Archivos"; detalle: "Comparte una carpeta elegida con Android"; interruptor: true; valor: !!p.perm.archivos; onToque: nucleo.orden({ o: "android_permiso", recurso: "archivos", v: !p.perm.archivos }) }
        Fila {
            visible: !!p.perm.archivos
            titulo: "Carpeta compartida"
            detalle: d.carpeta_archivos || (p.casa ? p.casa + "/Android" : "~/Android")
            onToque: p.app.preguntar({
                titulo: "Carpeta compartida con Android",
                texto: "Solo esta carpeta será visible para las apps Android; nunca tu carpeta personal completa.",
                opciones: [
                    { n: "Android (predeterminada)", d: p.casa + "/Android", f: () => nucleo.orden({ o: "android_config", clave: "carpeta_archivos", valor: p.casa + "/Android" }) },
                    { n: "Descargas", d: p.casa + "/Descargas", f: () => nucleo.orden({ o: "android_config", clave: "carpeta_archivos", valor: p.casa + "/Descargas" }) },
                    { n: "Documentos", d: p.casa + "/Documentos", f: () => nucleo.orden({ o: "android_config", clave: "carpeta_archivos", valor: p.casa + "/Documentos" }) }
                ]
            })
        }
    }

    Nota { text: "Todos los permisos empiezan cerrados. Mientras no haya control por app, activar un permiso aquí lo habilita para todas las apps Android instaladas." }
}
