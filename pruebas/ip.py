# Datos de la red e IP fija, con el servicio de red simulado.
from ensayo import *
import dbus
sistema(); os.environ['LIBILOS_PUERTA'] = '192.168.1.9'  # la única puerta que no contesta
b = subprocess.Popen(['dbus-daemon', '--session', '--print-address', '--nofork', '--address=unix:path=' + E + '/sistema'], stdout=subprocess.PIPE, text=True); os.environ['DBUS_SYSTEM_BUS_ADDRESS'] = b.stdout.readline().strip()
subprocess.Popen(['python3', '-m', 'dbusmock', '--system', '-t', 'networkmanager', '-p', '{"NetworkingEnabled": true, "WirelessEnabled": true}'], stdout=open(E + '/mock.log', 'a'), stderr=subprocess.STDOUT); time.sleep(2)
B = dbus.bus.BusConnection(os.environ['DBUS_SYSTEM_BUS_ADDRESS']); N = 'org.freedesktop.NetworkManager'; R = '/org/freedesktop/NetworkManager'; M = 'org.freedesktop.DBus.Mock'; U = dbus.UInt32
o = lambda r: dbus.Interface(B.get_object(N, r), M); nm = o(R); D = lambda d, s='sv': dbus.Dictionary(d, signature=s); P = dbus.ObjectPath
w = nm.AddWiFiDevice('w', 'wlan0', U(100)); ap = nm.AddAccessPoint(w, 'ap0', 'Casa', '00:00:00:00:00:01', U(2), U(5180), U(54), dbus.Byte(74), U(0x100))
con = nm.AddWiFiConnection(w, 'casa', 'Casa', 'wpa-psk'); C = N + '.Settings.Connection'
o(con).AddMethod(C, 'GetSettings', '', 'a{sa{sv}}', 'ret = self.puesta'); o(con).AddMethod(C, 'Update', 'a{sa{sv}}', '', 'self.puesta = args[0]')
o(con).AddMethod(C, 'GetSecrets', 's', 'a{sa{sv}}', 'ret = {"802-11-wireless-security": {"psk": "clave de prueba"}}')
c = dbus.Interface(B.get_object(N, con), C)
c.Update(D({'connection': D({'id': 'Casa', 'type': '802-11-wireless'}), '802-11-wireless': D({'ssid': dbus.ByteArray(b'Casa')}), '802-11-wireless-security': D({'key-mgmt': 'wpa-psk'}), 'ipv4': D({'method': 'auto', 'addresses': dbus.Array([], signature='au')})}, 'sa{sv}'))
J = E + '/activa'; open(J, 'w').close()
nm.AddObject(R + '/IP4Config/1', N + '.IP4Config', {'Gateway': '192.168.1.1', 'AddressData': dbus.Array([D({'address': '192.168.1.37', 'prefix': U(24)})], signature='a{sv}'), 'NameserverData': dbus.Array([D({'address': '192.168.1.1'}), D({'address': '9.9.9.9'})], signature='a{sv}')}, dbus.Array([], signature='(ssss)'))
nm.AddObject(R + '/IP6Config/1', N + '.IP6Config', {'AddressData': dbus.Array([D({'address': 'fe80::1', 'prefix': U(64)}), D({'address': '2001:db8:1234:5678:9abc:def0:1234:5678', 'prefix': U(64)})], signature='a{sv}')}, dbus.Array([], signature='(ssss)'))
nm.AddObject(R + '/ActiveConnection/a', N + '.Connection.Active', {'State': U(2), 'Id': 'Casa', 'Connection': P(con)}, dbus.Array([], signature='(ssss)'))
o(w).AddMethod(M, 'Enlaza', 'sa{sv}', '', 'self.props[args[0]].update(args[1])')
enlaza = lambda i, d: dbus.Interface(B.get_object(N, w), M).Enlaza(i, D(d))
enlaza(N + '.Device', {'ActiveConnection': P(R + '/ActiveConnection/a'), 'Ip4Config': P(R + '/IP4Config/1'), 'Ip6Config': P(R + '/IP6Config/1')}); enlaza(N + '.Device.Wireless', {'ActiveAccessPoint': P(ap), 'Bitrate': U(433000), 'HwAddress': '02:00:00:00:00:01'})
nm.AddMethod(N, 'ActivateConnection', 'ooo', 'o', "open('%s', 'a').write('x'); ret = dbus.ObjectPath('%s/ActiveConnection/a')" % (J, R))
def cuatro(): g = c.GetSettings()['ipv4']; return str(g['method']), str(g['address-data'][0]['address']) if 'address-data' in g else '', str(g.get('gateway', '')), [str(x) for x in g.get('dns-data', [])]
def cambia(y, a): punto(361, y, .3); escribe(a, .3)  # la ✕ del campo
veces = lambda: len(open(J).read())
abrir('wifi', espera=5); toca('Redes guardadas'); toca('Casa'); ve('Automática', '192.168.1.37', '255.255.255.0', '9.9.9.9', '5 GHz', '433 Mb/s'); foto('i1-datos'); arrastra((200, 700), (200, 200)); ve('2001:db8', '02:00:00'); nove('fe80'); foto('i1-datos-2'); arrastra((200, 200), (200, 750))
toca('Dirección IP', 0); toca('Fija'); time.sleep(.5); foto('i2-fija')
cambia(255, '192.168.2.50'); toca('Guardar'); ve('no son de la misma red'); foto('i3-error'); toca('Entendido'); igual((cuatro()[0], veces()), ('auto', 0), 'un dato malo no toca la red')
cambia(255, '192.168.1.50'); toca('Guardar'); ve('Dirección fija guardada', espera=6); igual(cuatro(), ('manual', '192.168.1.50', '192.168.1.1', ['192.168.1.1', '9.9.9.9']), 'fija'); igual(str(c.GetSettings()['802-11-wireless-security'].get('psk')), 'clave de prueba', 'conserva la contraseña'); igual('addresses' in c.GetSettings()['ipv4'], False, 'sin restos'); time.sleep(1); ve('Fija'); foto('i4-guardada')
n = veces(); toca('Dirección IP', 0); time.sleep(.4); cambia(447, '192.168.1.9'); toca('Guardar'); ve('no responde', 'volvió a quedar', espera=8); foto('i5-vuelve'); igual((cuatro()[2], veces() - n), ('192.168.1.1', 2), 'vuelve a la de antes'); toca('Entendido')
toca('Automática'); toca('Guardar'); ve('Dirección automática', espera=6); igual(cuatro(), ('auto', '', '', []), 'automática')
tema(texto='enorme'); time.sleep(.5); foto('i6-enorme'); b.terminate(); fin()
