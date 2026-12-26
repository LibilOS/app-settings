import QtQuick
import QtQuick.Shapes
import Libilos
// Código QR: siempre negro sobre blanco y con margen, para que cualquier cámara lo lea.
Rectangle { id: q; property var filas: []; readonly property int n: filas ? filas.length : 0; readonly property int k: Math.floor(width / (n + 8)); readonly property int m: Math.floor((width - k * n) / 2)
    color: "#FFFFFF"; radius: 24; height: width; Accessible.role: Accessible.Graphic; Accessible.name: "Código QR"
    Shape { anchors.fill: parent; visible: q.n > 0; ShapePath { strokeWidth: -1; strokeColor: "transparent"; fillColor: "#000000"; PathSvg { path: { let d = "M0 0"; (q.filas || []).forEach((l, y) => { for (let i = 0; i < l.length; i++) { let j = i; while (l[j] === "1") j++; if (j > i) { const w = (j - i) * q.k; d += "M" + (q.m + i * q.k) + " " + (q.m + y * q.k) + "h" + w + "v" + q.k + "h" + -w + "z"; i = j } } }); return d } } } } }
