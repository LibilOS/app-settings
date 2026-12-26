from ensayo import *
sistema(); abrir('bienvenida'); ve('Este es tu teléfono'); foto('1'); toca('Comenzar'); ve('Conéctate'); foto('2'); toca('Elegir una red'); ve('Wi-Fi'); toca('Atrás'); ve('Conéctate'); toca('Continuar'); foto('3'); toca('Continuar'); foto('4'); variantes('4'); toca('Continuar'); foto('5'); toca('Empezar'); time.sleep(1)
igual(json.load(open(os.path.expanduser('~/.config/libilos/shell.json'))).get('iniciado'), 'si', 'guardado'); cerrar(); abrir('actualizar'); foto('6'); fin()
