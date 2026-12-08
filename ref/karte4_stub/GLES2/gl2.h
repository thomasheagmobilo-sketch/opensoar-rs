// karte4: Ergaenzung zu ref/rec/GLES2/gl2.h (Aircraft-Bitmap-Zweig): Textur binden, Dreiecksstreifen zeichnen.
#pragma once
#include_next <GLES2/gl2.h>
#define GL_TEXTURE_2D 0x0DE1
#define GL_TRIANGLE_STRIP 0x0005
void glBindTexture(GLenum target, GLuint texture);
void glDrawArrays(GLenum mode, GLint first, GLsizei count);
