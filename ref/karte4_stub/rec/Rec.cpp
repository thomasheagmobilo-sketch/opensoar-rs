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
// karte4: Aufzeichnung der Aufrufe der Aircraft-Bitmap-Zeichnung (Farbe, Vertexzeiger, Textur, Zeichnen)
void glVertexAttrib4f(GLuint i, GLfloat r, GLfloat g, GLfloat b, GLfloat a) {
  rec::Emit("GL VATTR4 " + rec::U(i) + " " + rec::HexF(r) + " " + rec::HexF(g) + " " + rec::HexF(b) + " " + rec::HexF(a));
}
void glEnableVertexAttribArray(GLuint i) { rec::Emit("GL ENVA " + rec::U(i)); }
void glDisableVertexAttribArray(GLuint i) { rec::Emit("GL DISVA " + rec::U(i)); }
static const void *k4_ptr[8]; static GLenum k4_type[8];
void glVertexAttribPointer(GLuint i, GLint size, GLenum type, GLboolean norm, GLsizei stride, const void *p) {
  if (i < 8) { k4_ptr[i] = p; k4_type[i] = type; }
  rec::Emit("GL VAP " + rec::U(i) + " " + rec::D(size) + " " + rec::Hex4(type) + " " + rec::U(norm) + " " + rec::D(stride));
}
void glBindTexture(GLenum target, GLuint tex) { rec::Emit("GL BINDTEX " + rec::Hex4(target) + " " + rec::U(tex)); }
void glDrawArrays(GLenum mode, GLint first, GLsizei count) {
  std::string s = "GL DRAW " + rec::Hex4(mode) + " " + rec::D(first) + " " + rec::D(count);
  if (k4_ptr[1] && k4_type[1] == GL_SHORT) {
    const short *v = (const short *)k4_ptr[1]; s += " V";
    for (int k = 0; k < 2 * count; k++) s += " " + rec::D(v[k]);
  }
  if (k4_ptr[2] && k4_type[2] == GL_FLOAT) {
    const float *t = (const float *)k4_ptr[2]; s += " T";
    for (int k = 0; k < 2 * count; k++) s += " " + rec::HexF(t[k]);
  }
  rec::Emit(s);
}
