# Con servicios simulados: Wi-Fi, Bluetooth, hora, bloqueo y copias.
from ensayo import *
import dbus, sqlite3
sistema()
b = subprocess.Popen(['dbus-daemon', '--session', '--print-address', '--nofork', '--address=unix:path=' + E + '/sistema'], stdout=subprocess.PIPE, text=True); os.environ['DBUS_SYSTEM_BUS_ADDRESS'] = b.stdout.readline().strip()
def mock(t, *p): subprocess.Popen(['python3', '-m', 'dbusmock', '--system', '-t', t, *p], stdout=open(E + '/mock.log', 'a'), stderr=subprocess.STDOUT)
mock('networkmanager', '-p', '{"NetworkingEnabled": true, "WirelessEnabled": true}'); mock('bluez5'); mock('timedated'); time.sleep(3)
B = dbus.bus.BusConnection(os.environ['DBUS_SYSTEM_BUS_ADDRESS'])
nm = dbus.Interface(B.get_object('org.freedesktop.NetworkManager', '/org/freedesktop/NetworkManager'), 'org.freedesktop.DBus.Mock')
w = nm.AddWiFiDevice('w', 'wlan0', dbus.UInt32(100))
for i, (n, f, s) in enumerate([('Casa de prueba', 82, 0x100), ('Cafetería', 45, 0), ('Vecino', 20, 0x100)]): nm.AddAccessPoint(w, 'ap%d' % i, n, '00:00:00:00:00:0%d' % i, dbus.UInt32(2), dbus.UInt32(2400), dbus.UInt32(54), dbus.Byte(f), dbus.UInt32(s))
con = nm.AddWiFiConnection(w, 'casa', 'Casa de prueba', 'wpa-psk')
B.get_object('org.freedesktop.NetworkManager', con).AddMethod('org.freedesktop.NetworkManager.Settings.Connection', 'GetSecrets', 's', 'a{sa{sv}}', 'ret = {"802-11-wireless-security": {"psk": "clave;de:prueba"}}', dbus_interface='org.freedesktop.DBus.Mock')
B.get_object('org.freedesktop.timedate1', '/org/freedesktop/timedate1').AddMethod('org.freedesktop.timedate1', 'ListTimezones', '', 'as', 'ret = ["America/Mexico_City", "America/Tijuana", "Europe/Madrid"]', dbus_interface='org.freedesktop.DBus.Mock')
bz = dbus.Interface(B.get_object('org.bluez', '/org/bluez'), 'org.bluez.Mock'); bz.AddAdapter('hci0', 'LibilOS'); bz.AddDevice('hci0', '11:22:33:44:55:66', 'Audífonos de prueba')
def cl(**m):
    s = socket.socket(socket.AF_UNIX); s.settimeout(8); s.connect(E + '/clave/zocalo'); s.sendall((json.dumps(m) + '\n').encode()); return json.loads(s.makefile().readline())
def pin(t):
    for d in t: toca(d, e=.12)
    time.sleep(.9)
abrir('bloqueo', espera=1.5); toca('Crear un PIN'); pin('123456'); ve('fácil de adivinar'); pin('246810'); ve('Repite el PIN'); pin('246811'); ve('No coinciden'); pin('246810'); pin('246810'); ve('PIN guardado'); igual(cl(o='estado')['tipo'], 'pin', 'pin'); foto('30-bloqueo'); cerrar()
abrir('wifi', espera=6); ve('Casa de prueba', 'Cafetería', 'Abierta'); foto('31-wifi'); toca('Redes guardadas'); foto('32-guardadas'); toca('Casa de prueba'); ve('WPA2'); toca('Ver contraseña y código QR'); escribe('246810'); toca('Mostrar'); ve('clave;de:prueba'); foto('33-qr')
q = subprocess.run(['zbarimg', '-q', '--raw', E + '/fotos/33-qr.png'], capture_output=True, text=True).stdout.strip(); igual(q, 'WIFI:T:WPA;S:Casa de prueba;P:clave\\;de\\:prueba;;', 'qr'); cerrar()
abrir('bluetooth', espera=2.5); ve('Audífonos de prueba'); foto('34-bt'); toca('Audífonos de prueba'); time.sleep(2); foto('35-vinculado'); ve('Tus aparatos'); cerrar()
abrir('fecha', espera=1.5); foto('36-fecha'); toca('Fecha y hora automáticas'); toca('Zona horaria'); time.sleep(.6); foto('37-zonas'); ve('Mexico City'); cerrar()
D = os.path.expanduser('~/.local/share/libilos'); os.makedirs(D, exist_ok=True); c = sqlite3.connect(D + '/notas.db'); c.execute('pragma journal_mode=wal'); c.execute('create table n(t)'); c.execute("insert into n values('original')"); c.commit()
abrir('copias', espera=1.2); toca('Crear una copia'); escribe('contraseña larga'); toca('Continuar'); escribe('contraseña larga'); toca('Crear'); ve('Copia guardada', espera=15); foto('38-copia'); c.execute("update n set t='cambiado'"); c.commit(); c.close()
toca('Hoy'); toca('Restaurar'); escribe('equivocada'); toca('Restaurar'); ve('no coincide', espera=10); time.sleep(.5); toca('Hoy'); toca('Restaurar'); escribe('contraseña larga'); toca('Restaurar'); ve('Datos restaurados', espera=20); igual(sqlite3.connect(D + '/notas.db').execute('select t from n').fetchall(), [('original',)], 'restaurada')
b.terminate(); fin()
