# egui transparent window test

[![Build](https://github.com/roldyoran/egui-transparent-window-test/actions/workflows/build.yml/badge.svg)](https://github.com/roldyoran/egui-transparent-window-test/actions/workflows/build.yml)

Ventana de prueba con `egui` + `eframe`: ventana sin bordes, fondo 100%
transparente y la imagen `preevolucion.png` flotando al centro.

- Rust + `egui` (sin webview, sin Electron).
- Fondo transparente real (`ViewportBuilder::with_transparent` + `clear_color` a cero).
- Imagen embebida con `include_bytes!`: el `.exe` no necesita archivos externos.
- Lógica de encaje (`geometry.rs`) pura y con tests.

## Requisitos

- Windows 10 1903 o superior (x86_64).

## Instalación

Este repositorio **no se compila en local**: el único verificador es GitHub
Actions.

1. Haz push a `main` (o lanza el workflow `Build` a mano).
2. Abre la pestaña **Actions → Build → último run → Artifacts**.
3. Descarga `egui-transparent-window-test-windows-x86_64` y descomprime
   `egui-transparent-window-test.exe`.

> `cargo build --release` ya produce el binario final. El `.exe` usa el
> subsistema de Windows: al abrirlo **no** aparece una ventana de consola.

## Uso

- La imagen aparece centrada en una ventana flotante sin bordes.
- **Arrastrar:** botón izquierdo sobre la imagen mueve la ventana.
- **Cerrar:** tecla `Esc` (no hay botón X al no haber bordes) o Alt+F4.
- **Redimensionar:** la ventana es redimensionable; la imagen se reencaja
  manteniendo su proporción.

## Estructura

```text
src/
├── main.rs      arranque: solo configura y corre eframe
├── lib.rs       composición de módulos
├── app.rs       ventana transparente + imagen centrada
├── config.rs    constantes (título, tamaños, imagen embebida)
└── geometry.rs  encaje puro con tests (TDD, se verifica en Actions)
assets/
└── preevolucion.png  imagen mostrada (1500x1500)
```

## Metodología

TDD ligero: la geometría (`fit_size`, `centered_origin`) y las constantes
tienen tests unitarios en el mismo módulo. No se compila en local; `cargo fmt`,
`cargo clippy` y `cargo test` corren en GitHub Actions.

## Licencia

MIT — ver [LICENSE](LICENSE).
