//! A joint origin can save `turn`: `{"angle": degrees, "flip": bool}`, how the frame its snap
//! gives is turned about its own z and, with `flip`, turned over about its x (Edit Joint Origin,
//! `joint.origin_edit`). Older designs need no transformation: an origin without `turn` keeps
//! its snap's frame, as before; the last release warns about the newer format, opens what it can
//! read and keeps the rest.
