# firmware

This knows nothing about the system its running on. only knows about concepts like menu, boot, etc.
this is the app itself. so everything about the app runs here.

we will have a module for graphics, in this we have a framebuffer. the screen itself is basically a 128x64 size screen of pixels. our framebuffer will mimic this.
128x64=8192 bits. this is 1024 bytes. so we store framebuffer as an array of u8 thats 1024 long. u8 is a byte.
this will then have a function of draw_pixel. basically it will find that specific pixel in the framebuffer and flip it to 1.

from there we have like draw_line, then we would have draw_rectangle, draw_triangle, draw_circle/elipse. each one would just call previous ones,
all ending on draw_pixel. draw_char or draw_bitmap would be the same way. we start with a clear, then we have a present or flush.

framebuffer would be an object, it owns the 1024 bytes. graphics functions modify it, avr uploads it, simulator displays it.

font should be 6x8 or maybe 5x7. then we can make larger if we want.
font is going to be 6x8 (6 width, 8 height), and then 1 pixel on the right side will be left blank, will save file so we can change if need be.
