from ensayo import *
sistema()
abrir(espera=2.2); ve('Wi-Fi', 'Batería'); foto('00-indice'); toca('Buscar en Ajustes'); escribe('qr'); ve('Wi-Fi'); nove('Batería'); foto('00-buscar')
S = os.environ.get('PARTE', '1'); cerrar()
L = ['wifi', 'bluetooth', 'sim', 'compartir', 'pantalla', 'sonido', 'bateria', 'apariencia', 'inicio', 'accesibilidad', 'bloqueo', 'avisos', 'privacidad', 'apps', 'almacenamiento', 'copias', 'actualizar', 'fecha', 'idioma', 'informacion', 'app=org.libilos.Notas.desktop']
for i, k in enumerate(L): abrir(k, espera=1.0); foto('%02d-%s' % (i + 1, k.split('=')[0])); cerrar()
abrir('bloqueo', espera=1.2); fin()
