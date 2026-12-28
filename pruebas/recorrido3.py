# Bienvenida completa: solo el bloqueo es obligatorio y no se sale a medias.
from ensayo import *
def tecla(n): subprocess.run(['wtype', '-s', '150', '-k', 'Shift_L', '-s', '80', '-k', n]); time.sleep(.6)
# Aquí no hay servicio de idioma: su respuesta se da hecha.
def region(x): evento(t='fecha', idioma=x, idiomas=[k + '.UTF-8' for k in ('en_US', 'es_AR', 'es_CO', 'es_ES', 'es_MX', 'es_US')])
def guardado(k): return json.load(open(CFG)).get(k)
os.environ['LIBILOS_NUEVO'] = '1'; sistema(); abrir('bienvenida'); ve('Este es tu teléfono'); foto('1-hola')
tecla('Escape'); igual(cerrada(), None, 'Atrás no la cierra'); ve('Este es tu teléfono')
region('es_MX.UTF-8'); toca('Comenzar'); ve('Idioma y región', 'Español de México', 'Inglés'); foto('2-idioma'); region('es_CO.UTF-8'); toca('Continuar')
ve('¿Cómo te llamas?'); toca('Tu nombre'); escribe('  Ana   Ruiz '); foto('3-nombre'); toca('Continuar'); time.sleep(.5); igual(guardado('nombre'), 'Ana Ruiz', 'nombre')
ve('Protégelo'); nove('Continuar'); foto('4-bloqueo'); tecla('Escape'); ve('¿Cómo te llamas?'); toca('Continuar'); nove('Continuar')
def pin(n): [toca(c, e=.12) for c in n]; time.sleep(.5)
toca('Crear un PIN'); pin('123456'); ve('muy fácil'); tecla('Escape'); ve('Protégelo'); nove('Continuar')
toca('Crear un PIN'); pin('280519'); pin('280518'); ve('No coinciden'); pin('280519'); pin('280519'); time.sleep(1)
ve('Ya está protegido', 'Continuar'); foto('5-protegido'); igual(guardado('iniciado'), None, 'aún no termina'); toca('Continuar')
ve('Conéctate'); foto('6-wifi'); toca('Elegir una red'); nove('Conéctate'); toca('Atrás'); ve('Conéctate'); toca('Continuar'); ve('Hazlo tuyo'); foto('7-apariencia')
toca('Continuar'); ve('Listo, Ana Ruiz', 'al reiniciar'); foto('8-listo'); tema(iniciado='', nombre='Ana Ruiz', texto='enorme'); foto('8-enorme'); tema(iniciado='', nombre='Ana Ruiz', contraste='si', modo='oscuro'); foto('8-alto'); tema(nombre='Ana Ruiz')
toca('Empezar'); time.sleep(1.5); igual(guardado('iniciado'), 'si', 'guardado'); igual(cerrada(), 0, 'se cierra sola'); abrir('informacion'); ve('Ana Ruiz'); foto('9-informacion'); cerrar(); abrir('idioma'); region('es_MX.UTF-8'); ve('Español de México'); foto('9-ajuste-idioma'); fin()
