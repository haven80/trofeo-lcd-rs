# trofeo-lcd-rs v3.7.2

Two screens: the copies of the program no longer talk to the USB at the same moment, and they close without cutting a picture in half.

## Fixed in 3.7.2

- **One copy at a time on the USB (Windows).** Opening a screen, the handshake and each picture go through a lock that all the copies share, so two screens are never written to at the same instant. Reported: with a second screen configured, the second screen could stop answering altogether (it disappeared from the USB until it was plugged into another computer), while one copy alone was always fine.
- **The program closes cleanly (shutting down, Exit in the tray, closing the window).** Until now it was ended on the spot, even in the middle of a picture, and the first copy ended the others the same way. Some screens then wait for the rest of the picture and stop answering until they are unplugged: reported as "the second screen is off after shutting down and starting again". Now the picture that is going out is finished, the screen is let go and only then the program ends (Windows is given up to 4 seconds). The other copies watch the first one and end by themselves when it ends.
- **The copies start one after the other.** The first copy waits 3 seconds before it starts each of the others, so the screens do not all start at once.

## Notes

- This is a precaution against two copies colliding on the USB; it is not confirmed yet that it is the cause. If a screen still disappears from the USB (`trofeo_lcd --lcd-list` shows fewer screens than are plugged in), send `trofeo-screenN.log` and say whether the Device Manager shows an "unknown USB device".
- Nothing changes with a single screen.
