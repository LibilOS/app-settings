# Fecha y hora por separado, e Información con lo que se detecta en un equipo simulado como el Redmi.
from ensayo import *
import dbus, struct, datetime
sistema()
b = subprocess.Popen(['dbus-daemon', '--session', '--print-address', '--nofork', '--address=unix:path=' + E + '/sistema'], stdout=subprocess.PIPE, text=True); os.environ['DBUS_SYSTEM_BUS_ADDRESS'] = b.stdout.readline().strip()
subprocess.Popen(['python3', '-m', 'dbusmock', '--system', '-t', 'timedated'], stdout=open(E + '/mock.log', 'a'), stderr=subprocess.STDOUT); time.sleep(2)
T = dbus.bus.BusConnection(os.environ['DBUS_SYSTEM_BUS_ADDRESS']).get_object('org.freedesktop.timedate1', '/org/freedesktop/timedate1')
T.AddMethod('org.freedesktop.timedate1', 'SetTime', 'xbb', '', '', dbus_interface='org.freedesktop.DBus.Mock')
def puestas(): return [datetime.datetime.fromtimestamp(int(a[0]) / 1e6) for _, n, a in T.GetCalls(dbus_interface='org.freedesktop.DBus.Mock') if n == 'SetTime']
def auto(): return bool(T.Get('org.freedesktop.timedate1', 'NTP', dbus_interface='org.freedesktop.DBus.Properties'))
R = E + '/equipo/'
def pon(p, t): os.makedirs(os.path.dirname(R + p), exist_ok=True); open(R + p, 'wb').write(t if isinstance(t, bytes) else t.encode())
pon('proc/device-tree/model', 'Xiaomi Redmi Note 9 Pro (Global, Huaxing)\0'); pon('proc/device-tree/compatible', 'xiaomi,joyeuse-huaxing\0xiaomi,joyeuse\0qcom,sm7125\0'); pon('proc/device-tree/soc@0/gpu@5000000/compatible', 'qcom,adreno-618.0\0qcom,adreno\0')
pon('proc/device-tree/memory@80000000/reg', struct.pack('>6Q', 0x80000000, 0x3cc00000, 0xc0000000, 0x40000000, 0x100000000, 0x100000000)); pon('sys/devices/soc0/machine', 'SM7125\n'); pon('sys/devices/soc0/family', 'Snapdragon\n')
for i in range(8): pon(f'sys/devices/system/cpu/cpu{i}/cpufreq/cpuinfo_max_freq', '1804800\n' if i < 6 else '2323200\n')
pon('sys/class/block/sda/size', '240959488\n'); pon('sys/class/block/sda/device/vendor', 'SKhynix \n'); pon('sys/class/net/wlan0/phy80211/x', ''); pon('sys/class/bluetooth/hci0/x', ''); pon('sys/class/nfc/nfc0/x', ''); pon('sys/class/leds/white:flash/x', '')
for i, n in enumerate(['msm_csiphy0', 's5kgw1 12-003d', 'dw9800 12-000c', 'ov16a1q 14-0010', 's5k5e9 13-002d', 'dw9714 13-000c']): pon(f'sys/class/video4linux/v4l-subdev{i}/name', n)
for i, n in enumerate(['aw8624-haptics', 'Focaltech FT8756 Touchscreen', 'Xiaomi-miatoll Headset Jack']): pon(f'sys/class/input/input{i}/name', n)
pon('sys/class/drm/card0-DSI-1/status', 'connected\n'); pon('sys/class/drm/card0-DSI-1/modes', '1080x2400\n')
abrir('fecha', espera=2); ve('Fecha y hora automáticas', 'Fecha', 'Hora', 'Zona horaria'); foto('1-fecha'); 
if not auto(): toca('Fecha y hora automáticas'); time.sleep(1)
igual(auto(), True, 'automática'); toca('Hora'); ve('¿Ponerla a mano?'); foto('2-pregunta'); toca('Cancelar'); igual((auto(), len(puestas())), (True, 0), 'cancelar no cambia')
toca('Hora'); toca('A mano'); time.sleep(1); igual(auto(), False, 'pasa a mano'); foto('3-hora'); toca('Guardar'); time.sleep(.6); l = puestas(); igual(len(l), 1, 'pone la hora'); igual(l[0].date(), datetime.date.today(), 'la fecha no cambia')
ve('Puestas a mano'); toca('Fecha'); time.sleep(.6); foto('4-dia'); toca('Guardar'); time.sleep(.6); igual(len(puestas()), 2, 'pone la fecha'); d = puestas()[-1]; igual(abs((d - datetime.datetime.now()).total_seconds()) < 5, True, 'la hora no cambia'); cerrar()
abrir('informacion', espera=2.5, env={'LIBILOS_EQUIPO': E + '/equipo'}); ve('Xiaomi Redmi Note 9 Pro'); foto('5-info'); vistos = set()
for i in range(7): vistos |= set(textos()); foto(f'6-info{i}'); arrastra((200, 600), (200, 450)); time.sleep(.7)
for x in ('Snapdragon 720G (SM7125)\n2 núcleos a 2.3 GHz y 6 a 1.8 GHz', 'Adreno 618', '6 GB', '128 GB', '1080 × 2400\nTáctil Focaltech FT8756', 'Wi-Fi, Bluetooth, NFC', 'Vibración, flash, entrada de audífonos', 'Sensor S5KGW1', 'LibilOS todavía no la detecta'): igual(x in vistos, True, x)
cerrar()
abrir('informacion', espera=2.5, env={'LIBILOS_EQUIPO': '/no-existe'}); nove('Snapdragon'); nove('Gran angular'); foto('9-vacio'); b.terminate(); fin()
