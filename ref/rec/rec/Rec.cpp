#include "rec/Rec.hpp"
#include "GLES2/gl2.h"

namespace rec {
std::string &Log() noexcept { static std::string l; return l; }
}

void glEnable(GLenum cap) { rec::Emit("GL ENABLE " + rec::Hex4(cap)); }
void glDisable(GLenum cap) { rec::Emit("GL DISABLE " + rec::Hex4(cap)); }
void glBlendFunc(GLenum s, GLenum d) { rec::Emit("GL BLENDFUNC " + rec::Hex4(s) + " " + rec::Hex4(d)); }
void glBlendColor(GLfloat r, GLfloat g, GLfloat b, GLfloat a) {
  rec::Emit("GL BLENDCOLOR " + rec::HexF(r) + " " + rec::HexF(g) + " " + rec::HexF(b) + " " + rec::HexF(a));
}
void glScissor(GLint x, GLint y, GLsizei w, GLsizei h) {
  rec::Emit("GL SCISSOR " + rec::D(x) + " " + rec::D(y) + " " + rec::D(w) + " " + rec::D(h));
}
// Die folgenden Aufrufe kommen nur aus Pen::Bind/Color::Bind (nicht von der Aufzeichnungs-Canvas): ohne Wirkung.
void glLineWidth(GLfloat) {}
void glUniform4f(GLint, GLfloat, GLfloat, GLfloat, GLfloat) {}
void glVertexAttrib4f(GLuint, GLfloat, GLfloat, GLfloat, GLfloat) {}
void glEnableVertexAttribArray(GLuint) {}
void glDisableVertexAttribArray(GLuint) {}
void glVertexAttribPointer(GLuint, GLint, GLenum, GLboolean, GLsizei, const void *) {}
