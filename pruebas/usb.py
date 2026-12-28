# Pasar archivos por el cable: sin cable no se enciende, con cable espera a que esté listo, y la dirección se ve. El servicio es de mentira.
from ensayo import *
sistema(); S = E + '/sis'; T = S + '/sys/class/typec'; [os.makedirs(S + x) for x in ('/sys/class/udc/a', '/sys/class/typec/port0', '/run/libilos-usb')]
open(E + '/bin/systemctl', 'w').write(f'''#!/bin/sh
A={E}/activo; L={S}/run/libilos-usb/estado
case "$*" in *"is-active libilos-usb.service") [ -e $A ];; "start libilos-usb.service") echo start >> {E}/ordenes; touch $A; (sleep 1.5; echo '{{"mtp":true,"pagina":"http://172.16.42.1"}}' > $L) > /dev/null 2>&1 &;; "stop libilos-usb.service") echo stop >> {E}/ordenes; rm -f $A $L;; *) exit 1;; esac
'''); os.chmod(E + '/bin/systemctl', 0o755)
def ordenes(): return open(E + '/ordenes').read().split() if os.path.exists(E + '/ordenes') else []
abrir(espera=2.5, env={'LIBILOS_USB': S}); toca('Buscar en Ajustes'); escribe('computadora'); toca('Cable USB'); time.sleep(1); ve('Conecta el teléfono a la computadora con un cable'); foto('1-sin-cable')
toca('Pasar archivos'); time.sleep(1); igual(ordenes(), [], 'sin cable no se enciende'); ve('Conecta primero')
os.makedirs(T + '/port0-partner'); time.sleep(4.5); ve('Deja que la computadora vea tus archivos'); toca('Pasar archivos'); time.sleep(.5); ve('Preparando'); time.sleep(2.5); igual(ordenes(), ['start'], 'se enciende una vez'); ve('Windows y Linux', '172.16.42.1'); foto('2-listo')
toca('Pasar archivos'); time.sleep(1.5); igual(ordenes(), ['start', 'stop'], 'se apaga'); nove('172.16.42.1'); cerrar()
abrir(espera=2, env={'LIBILOS_USB': E + '/nada'}); toca('Buscar en Ajustes'); escribe('computadora'); ve('Ningún ajuste coincide.'); fin()
