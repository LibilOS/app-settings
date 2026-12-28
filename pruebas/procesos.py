# Apps y procesos en uso: memoria y procesador de cada una, y cierre a la fuerza. Los procesos son dos de verdad vistos por un /proc imitado.
from ensayo import *
sistema(); P = E + '/proc'; os.makedirs(P); [os.symlink('/proc/' + x, P + '/' + x) for x in ('stat', 'meminfo')]
def pon(codigo, orden, grupo):
    h = subprocess.Popen([sys.executable, '-c', codigo]); d = f'{P}/{h.pid}'; os.makedirs(d); [os.symlink(f'/proc/{h.pid}/{x}', d + '/' + x) for x in ('stat', 'statm', 'smaps_rollup')]
    open(d + '/cmdline', 'w').write(orden + '\0'); open(d + '/cgroup', 'w').write('0::/user.slice/' + grupo); return h
# Una app que trabaja sin parar y no hace caso al cierre, otra quieta y un servicio.
a = pon('import signal\nsignal.signal(15, signal.SIG_IGN)\nx = bytearray(60_000_000)\nwhile 1: pass', '/app/bin/calculadora', 'app-flatpak-org.libilos.Calculadora-7.scope')
b = pon('import time\ntime.sleep(300)', '/app/bin/notas', 'app-flatpak-org.libilos.Notas-8.scope'); s = pon('import time\ntime.sleep(300)', '/usr/sbin/ModemManager', 'ModemManager.service')
abrir(espera=2, env={'LIBILOS_PROC': P}); toca('Buscar en Ajustes'); escribe('procesos'); toca('Apps'); time.sleep(.8); foto('1-apps'); toca('En uso ahora'); time.sleep(4); ve('Memoria', 'Procesador', 'Calculadora', 'Notas', 'Todos los procesos'); nove('ModemManager'); nove('Midiendo'); foto('2-en-uso')
toca('Todos los procesos'); time.sleep(3); ve('ModemManager', 'calculadora'); foto('3-todos'); toca('Atrás'); time.sleep(1)
toca('Calculadora'); time.sleep(.5); foto('4-opciones'); toca('Forzar cierre'); time.sleep(.5); ve('Puedes perder lo que no hayas guardado'); foto('5-pregunta'); toca('Cerrar'); time.sleep(5)
igual(a.poll() is not None, True, 'se cierra aunque no quiera'); igual(b.poll(), None, 'la otra sigue'); igual(s.poll(), None, 'el servicio sigue'); nove('Calculadora'); ve('Notas'); foto('6-despues'); b.kill(); s.kill(); fin()
