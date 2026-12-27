# El ajuste de Wi-Fi y redes para la ubicación: apagado de fábrica y con aviso al activarlo.
from ensayo import *
def dato(k): return json.load(open(CFG)).get(k) if os.path.exists(CFG) else None
abrir('privacidad', espera=3); nove('Usar Wi-Fi y redes móviles'); toca('Ubicación'); time.sleep(.6); ve('Usar Wi-Fi y redes móviles', 'Apagado. Solo se usa el GPS'); foto('1-apagado'); igual(dato('ubicacion_red'), None, 'de fábrica')
toca('Usar Wi-Fi y redes móviles'); time.sleep(.5); foto('2-aviso'); toca('Cancelar'); time.sleep(.5); igual(dato('ubicacion_red'), None, 'cancelar no activa')
toca('Usar Wi-Fi y redes móviles'); time.sleep(.5); toca('Activar'); time.sleep(.6); foto('3-activado'); igual(dato('ubicacion_red'), True, 'activado'); toca('Usar Wi-Fi y redes móviles'); time.sleep(.6); igual(dato('ubicacion_red'), False, 'se apaga'); fin()
