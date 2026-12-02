# trofeo-lcd-rs v3.7.1

Screens that recover by themselves: no more ending on a USB error, and saving the settings no longer interrupts the picture.

## Fixed in 3.7.1

- **A screen that stops answering no longer ends the program.** After a USB error ("Pipe error") the program clears the pipe and carries on; if it keeps failing it connects to the screen again by itself, as many times as it takes, and goes on with the same settings. Until now any USB error closed the program, and with two screens the copies closed together. It applies to a single screen too.
- **Saving the settings no longer interrupts the picture.** A background picture or video that did not change is not loaded again when the settings file is saved: decoding a big photo took seconds, and in that pause the screen went back to its logo and then refused pictures. If a pause of more than a few seconds happens anyway, the program connects to the screen again at once.
- **Start-up waits for the screen.** The program tries for a minute to open its screen (the computer may have just started, or a copy may still be closing) before it gives up.
- **The first copy keeps the other screens going.** With more than one screen, a copy that ended is started again after 5 seconds (longer if it keeps ending, up to a minute). Both runs are in `trofeo-screenN.log`.
- The lines about the screen, the reconnecting and the restarted copies in the log now have the time.

## Notes

- Nothing changes with settings you already have.
- If the screens still go back to their logo and do not come back, send `trofeo-screenN.log` (and the output of `trofeo_lcd --lcd-list`): the log now says what happened and when.
