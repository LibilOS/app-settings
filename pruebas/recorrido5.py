# NFC: solo aparece si el teléfono lo tiene, y el interruptor guarda la preferencia que lee la Shell.
from ensayo import *
sistema(); os.makedirs(E + '/nfc/nfc0'); os.makedirs(E + '/sin')
abrir(espera=2.5, env={'LIBILOS_NFC': E + '/sin'}); ve('Compartir red'); toca('Buscar en Ajustes'); escribe('etiquetas'); ve('Ningún ajuste coincide.'); cerrar()
abrir('nfc', espera=2.5, env={'LIBILOS_NFC': E + '/nfc'}); ve('Leer etiquetas NFC'); toca('Leer etiquetas NFC'); time.sleep(.6)
igual(json.load(open(CFG)).get('nfc'), True, 'se guarda encendido'); foto('nfc'); toca('Leer etiquetas NFC'); time.sleep(.6); igual(json.load(open(CFG)).get('nfc'), False, 'y apagado'); cerrar()
abrir(espera=2.5, env={'LIBILOS_NFC': E + '/nfc'}); toca('Buscar en Ajustes'); escribe('etiquetas'); ve('NFC'); fin()
