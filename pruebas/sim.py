# SIM y operador con el módem simulado. PRUEBA=dos ensaya dos tarjetas.
from ensayo import *
sistema(); os.environ['DBUS_SYSTEM_BUS_ADDRESS'] = os.environ['DBUS_SESSION_BUS_ADDRESS']; Q = E + '/datos.zocalo'; os.environ['LIBILOS_DATOS_ZOCALO'] = Q; dichas = []
import threading
d = {'ok': True, 'encendidos': True, 'fase': 'conectados', 'viaje': False, 'apn': 'viejo.apn', 'usuario': ''}; l = socket.socket(socket.AF_UNIX); l.bind(Q); l.listen(5)
def datos():
    while True:
        c = l.accept()[0]; m = json.loads(c.makefile().readline())
        if m['o'] == 'apn': d['apn'] = m['apn']; dichas.append(m['apn'])
        c.sendall((json.dumps(d) + '\n').encode()); c.close()
threading.Thread(target=datos, daemon=True).start(); X = E + '/modem.log'
def modem(*a): return subprocess.Popen(['python3', E + '/modem-falso.py', *a], stdout=open(X, 'w'), stderr=subprocess.STDOUT)
baja = lambda: arrastra((200, 650), (200, 150))
hecho = lambda: open(X).read().split('\n')[:-1]
m = modem('error'); time.sleep(1.2); abrir('sim', espera=2.5); ve('ranura 1 de 2', 'Operador'); nove('SIM en uso'); foto('s1-sim')
toca('Tipo de red'); time.sleep(.4); foto('s2-tipos'); igual(sum(x == '4G, 3G y 2G' for x in textos()) <= 2, True, 'tipos sin repetir'); toca('4G y 3G'); time.sleep(.8); igual(hecho(), ['modos 24 16'], 'prefiere 4G')
toca('Operador'); ve('001 01', 'VoLTE', 'Listas', 'internet.ensayo', '10.20.30.40', 'Recomendado'); foto('s3-operador')
toca('Buscar redes'); ve('¿Buscar redes?'); toca('Buscar'); ve('Buscando redes'); ve('En uso · 4G', espera=5); baja(); ve('Vecina', '4G, 3G', 'No admite tu SIM'); foto('s4-redes')
toca('Falla'); toca('Usar'); ve('no aceptó tu SIM', espera=6); igual(hecho()[-2:], ['registra 00104', 'registra auto'], 'vuelve sola'); toca('Entendido')
baja(); toca('Buscar redes'); toca('Buscar'); ve('En uso · 4G', espera=5); baja(); toca('Vecina'); toca('Usar'); ve('Conectado a la red elegida', espera=5); igual(hecho()[-1], 'registra 00102', 'elige'); igual(json.load(open(CFG)).get('simRed'), '00102', 'se recuerda'); ve('Red fija: 001 02'); foto('s5-fija')
baja(); toca('Volver a la configuración'); toca('Restablecer'); ve('Configuración automática', espera=5); time.sleep(.5); igual((hecho()[-2:].sort(), sorted(hecho()[-2:]), dichas, json.load(open(CFG)).get('simRed')), (None, ['modos 28 16', 'registra auto'], [''], ''), 'automática')
print(subprocess.run(['dbus-send', '--session', '--print-reply', '--dest=org.freedesktop.ModemManager1', '/org/freedesktop/ModemManager1/Modem/0', 'org.libilos.ModemFalso.Entra', 'string:5500000000'], capture_output=True, text=True)); time.sleep(.5); print(' ', hecho()[-3:]); n = len(hecho()); baja(); toca('Buscar redes'); toca('Buscar'); ve('Termina la llamada'); igual(len(hecho()), n, 'no toca una llamada'); toca('Entendido')
cerrar(); m.kill(); m.wait(); m = modem('dos'); time.sleep(1.2); abrir('sim', espera=2.5); ve('SIM en uso', 'Ranura 2'); foto('s6-dos'); toca('Ranura 2'); ve('¿Usar la SIM de la ranura 2?'); toca('Cambiar'); time.sleep(1); igual(hecho(), ['ranura 2'], 'cambia'); ve('Segunda', espera=5); m.kill(); fin()
