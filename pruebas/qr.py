# Conectarse con el código de una red. El servicio de red es simulado.
from ensayo import *
import dbus
sistema()
b = subprocess.Popen(['dbus-daemon', '--session', '--print-address', '--nofork', '--address=unix:path=' + E + '/sistema'], stdout=subprocess.PIPE, text=True); os.environ['DBUS_SYSTEM_BUS_ADDRESS'] = b.stdout.readline().strip()
subprocess.Popen(['python3', '-m', 'dbusmock', '--system', '-t', 'networkmanager', '-p', '{"NetworkingEnabled": true, "WirelessEnabled": true}'], stdout=open(E + '/mock.log', 'a'), stderr=subprocess.STDOUT); time.sleep(2)
B = dbus.bus.BusConnection(os.environ['DBUS_SYSTEM_BUS_ADDRESS']); N = 'org.freedesktop.NetworkManager'; o = B.get_object(N, '/org/freedesktop/NetworkManager'); nm = dbus.Interface(o, 'org.freedesktop.DBus.Mock'); P = dbus.Interface(o, dbus.PROPERTIES_IFACE)
w = nm.AddWiFiDevice('w', 'wlan0', dbus.UInt32(30))
for i, (n, s) in enumerate([('Mi;casa ñ', 0x100), ('Solo tres', 0x400), ('Libre', 0)]): nm.AddAccessPoint(w, 'ap%d' % i, n, '00:00:00:00:00:0%d' % i, dbus.UInt32(2), dbus.UInt32(2400), dbus.UInt32(54), dbus.Byte(70), dbus.UInt32(s))
# El servicio simulado no crea conexiones: anota lo que le piden y responde con una ya activa, o que falla si la clave es «equivocada».
J = E + '/pedidas'; open(J, 'w').close(); A = N + '.Connection.Active'
for x, e in (('bien', 2), ('mal', 4)): nm.AddObject('/org/freedesktop/NetworkManager/ActiveConnection/' + x, A, {'State': dbus.UInt32(e), 'Id': x}, dbus.Array([], signature='(ssss)'))
nm.AddObject('/org/freedesktop/NetworkManager/Settings/nueva', N + '.Settings.Connection', dbus.Dictionary({}, signature='sv'), [('Delete', '', '', "open('%s', 'a').write('BORRADA\\n')" % J)])
nm.AddMethod(N, 'AddAndActivateConnection', 'a{sa{sv}}oo', 'oo', """import json
s = args[0]; k = s.get('802-11-wireless-security', {}); m = k.get('psk', '') == 'equivocada'
open('%s', 'a').write(json.dumps([bytes(s['802-11-wireless']['ssid']).decode(), str(k.get('key-mgmt', '')), str(k.get('psk', '')), bool(s['802-11-wireless']['hidden'])]) + chr(10))
r = '/org/freedesktop/NetworkManager/'; ret = (dbus.ObjectPath(r + 'Settings/nueva'), dbus.ObjectPath(r + 'ActiveConnection/' + ('mal' if m else 'bien')))""" % J)
def redes(): return [json.loads(x) if x[0] == '[' else x for x in open(J).read().splitlines()]
def otro(t): subprocess.run([E + '/bin/libilos-app', '/x/settings', t], env=dict(os.environ, LIBILOS_PRUEBA=''), timeout=8); time.sleep(.8)
abrir('WIFI:T:WPA;S:Mi\\;casa ñ;P:cl\\:ave\\\\123;;', espera=2.5); ve('¿Conectarse a Mi;casa ñ?'); foto('q1-pregunta'); igual(redes(), [], 'no conecta sin preguntar'); toca('Conectar'); ve('Conectado a Mi;casa', espera=6); foto('q2-lista')
igual(redes()[-1:], [['Mi;casa ñ', 'wpa-psk', 'cl:ave\\123', False]], 'la red y su contraseña')
P.Set(N, 'WirelessEnabled', False); time.sleep(2.5); otro('wifi:S:Solo tres;T:WPA;P:clave de tres'); ve('¿Conectarse a Solo tres?', 'Se encenderá'); foto('q3-apagado'); toca('Conectar'); time.sleep(3.5)
igual(bool(P.Get(N, 'WirelessEnabled')), True, 'enciende el Wi-Fi'); igual(redes()[-1:], [['Solo tres', 'sae', 'clave de tres', False]], 'WPA3 y código sin cierre')
otro('WIFI:T:nopass;S:Libre;;'); ve('no tiene contraseña'); toca('Conectar'); time.sleep(3); igual(redes()[-1:], [['Libre', '', '', False]], 'red abierta')
otro('WIFI:T:WPA;S:Escondida;P:12345678;H:true;;'); toca('Conectar'); ve('Conectado a Escondida', espera=16); igual(redes()[-1:], [['Escondida', 'wpa-psk', '12345678', True]], 'red oculta')
otro('WIFI:T:WPA;S:Mi\\;casa ñ;P:equivocada;;'); toca('Conectar'); ve('No se pudo conectar'); toca('Entendido'); igual(redes()[-1:], ['BORRADA'], 'quita la que no sirvió')
n = redes(); otro('WIFI:T:WPA;P:12345678;;'); ve('no trae una red'); otro('WIFI:T:WPA;S:Mi\\;casa ñ;;'); ve('no trae la contraseña')
otro('WIFI:T:WPA2-EAP;S:Oficina;I:yo;P:secreta99;;'); toca('Conectar'); ve('Las redes con usuario'); toca('Entendido')
otro('WIFI:T:WPA;S:Lejana;P:12345678;;'); toca('Conectar'); ve('No se ve esa red', espera=16); foto('q4-lejos'); toca('Entendido'); igual(redes(), n, 'lo que falla no pide nada')
b.terminate(); fin()
