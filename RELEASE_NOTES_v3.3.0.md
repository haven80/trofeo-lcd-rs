# trofeo-lcd-rs v3.3.0

Four contributions by **[smirnus](https://github.com/smirnus)** — thank you! They are merged with their authorship kept (pull requests #21, #23, #24 and #25).

## Added in 3.3.0

- **Performance settings** (#21). `performance_max_fps` caps the frame rate of every screen (`0` = no cap, `1`-`30`), `performance_sensor_interval_ms` sets how often CPU, memory, GPU, network and disk are read (`250`-`5000`, default `500`; higher uses less CPU) and `performance_spectrum_fps` how often the spectrum is recomputed (`0` = every frame, `5`-`60`; the audio capture stays continuous). Restart after changing them. The defaults change nothing. In the settings editor under *System*.
- **One bar per CPU thread** (#24). `cards_cpu_threads = true` draws the load of each logical processor next to the CPU value in the `cards` screen, with "N cores · M threads" below. Off by default.
- **History graph contrast** (#25). `cards_history_contrast` (`0`-`400` %, default `100`) sets how visible the graph behind each card is: `0` hides it, higher values make it stronger.
- **A `drives` panel** (#23). A new panel for the `deck`, `cards`, `orbit` and `console` screens: one bar per drive letter, filled to how much of it is used, with the free space in the header.

## Notes

- Everything is off, or unchanged, by default: an existing configuration looks and behaves as before.
- Documentation: the options guide, `trofeo.conf.example`, the history and the README.
- The *Spectrum cards* for the `cards` screen (#22) are not in this version yet.
