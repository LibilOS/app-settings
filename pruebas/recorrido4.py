# El giro se prende y se apaga desde Pantalla, y queda guardado donde lo lee la Shell.
from ensayo import *
sistema(); C = os.path.expanduser('~/.config/libilos/shell.json')
g = lambda: json.load(open(C)).get('girar') if os.path.exists(C) else None
abrir('pantalla', espera=1.5); ve('Brillo automático', 'Girar la pantalla'); toca('Girar la pantalla'); time.sleep(1); igual(g(), True, 'prende'); foto('1-girar')
toca('Girar la pantalla'); time.sleep(1); igual(g(), False, 'apaga'); fin()
