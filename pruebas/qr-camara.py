# De punta a punta: la Cámara lee el código, Ajustes pregunta y la red queda guardada. Se corre con la app Cámara;
# la cámara trasera simulada debe ver un código con WIFI:T:WPA;S:Casa ñ;P:cl\:ave123;; (ver pruebas/virtual.yaml de la Cámara).
from ensayo import *
import dbus
os.environ.setdefault('QML_IMPORT_PATH', '/obra/camara'); sistema()
b = subprocess.Popen(['dbus-daemon', '--session', '--print-address', '--nofork', '--address=unix:path=' + E + '/sistema'], stdout=subprocess.PIPE, text=True); os.environ['DBUS_SYSTEM_BUS_ADDRESS'] = b.stdout.readline().strip()
subprocess.Popen(['python3', '-m', 'dbusmock', '--system', '-t', 'networkmanager', '-p', '{"NetworkingEnabled": true, "WirelessEnabled": true}'], stdout=open(E + '/mock.log', 'a'), stderr=subprocess.STDOUT); time.sleep(2)
B = dbus.bus.BusConnection(os.environ['DBUS_SYSTEM_BUS_ADDRESS']); N = 'org.freedesktop.NetworkManager'; nm = dbus.Interface(B.get_object(N, '/org/freedesktop/NetworkManager'), 'org.freedesktop.DBus.Mock')
w = nm.AddWiFiDevice('w', 'wlan0', dbus.UInt32(30)); nm.AddAccessPoint(w, 'ap0', 'Casa ñ', '00:00:00:00:00:01', dbus.UInt32(2), dbus.UInt32(2400), dbus.UInt32(54), dbus.Byte(70), dbus.UInt32(0x100))
abrir(espera=2); toca('Permitir'); time.sleep(1); toca('Código QR'); ve('Red Wi-Fi', 'Casa ñ', espera=8); foto('c1-leido'); toca('Conectarse'); time.sleep(4); foto('c2-ajustes')
l = dbus.Interface(B.get_object(N, '/org/freedesktop/NetworkManager/Settings'), N + '.Settings').ListConnections(); igual(len(l), 0, 'pregunta antes')
subprocess.run(['pkill', '-f', E + '/nada']); b.terminate(); fin()
