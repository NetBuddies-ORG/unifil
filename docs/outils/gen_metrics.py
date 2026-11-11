# Génère crates/core-model/src/metrics.rs à partir des fichiers AFM des 14 polices standard d'Adobe.
# Usage : python3 docs/outils/gen_metrics.py <dossier des .afm> > crates/core-model/src/metrics.rs

import sys, re
D = sys.argv[1]
names = ("space exclam quotedbl numbersign dollar percent ampersand quotesingle parenleft parenright asterisk plus comma hyphen period slash "
 "zero one two three four five six seven eight nine colon semicolon less equal greater question at "
 + " ".join(chr(c) for c in range(65, 91)) + " bracketleft backslash bracketright asciicircum underscore grave "
 + " ".join(chr(c) for c in range(97, 123)) + " braceleft bar braceright asciitilde -").split()
assert len(names) == 96, len(names)  # 32..127
hi = ("Euro - quotesinglbase florin quotedblbase ellipsis dagger daggerdbl circumflex perthousand Scaron guilsinglleft OE - Zcaron - "
 "- quoteleft quoteright quotedblleft quotedblright bullet endash emdash tilde trademark scaron guilsinglright oe - zcaron Ydieresis "
 "space exclamdown cent sterling currency yen brokenbar section dieresis copyright ordfeminine guillemotleft logicalnot hyphen registered macron "
 "degree plusminus twosuperior threesuperior acute mu paragraph periodcentered cedilla onesuperior ordmasculine guillemotright onequarter onehalf threequarters questiondown "
 "Agrave Aacute Acircumflex Atilde Adieresis Aring AE Ccedilla Egrave Eacute Ecircumflex Edieresis Igrave Iacute Icircumflex Idieresis "
 "Eth Ntilde Ograve Oacute Ocircumflex Otilde Odieresis multiply Oslash Ugrave Uacute Ucircumflex Udieresis Yacute Thorn germandbls "
 "agrave aacute acircumflex atilde adieresis aring ae ccedilla egrave eacute ecircumflex edieresis igrave iacute icircumflex idieresis "
 "eth ntilde ograve oacute ocircumflex otilde odieresis divide oslash ugrave uacute ucircumflex udieresis yacute thorn ydieresis").split()
assert len(hi) == 128, len(hi)
names += hi  # index = code - 32
def afm(path):
    w = {}
    for line in open(path, encoding='latin-1'):
        m = re.match(r'C (-?\d+) ; WX (\d+) ; N (\S+)', line)
        if m: w[m.group(3)] = int(m.group(2))
    return w
def table(path):
    w = afm(path)
    out = []
    for n in names:
        out.append(0 if n == '-' else w.get(n, w['bullet'] if n == 'Euro' else None))
    assert None not in out
    return out
reg, bold = table(D + '/Helvetica.afm'), table(D + '/Helvetica-Bold.afm')
delta = afm(D + '/Symbol.afm')['Delta']
# Unicode for codes 128..159 in WinAnsi (cp1252); undefined slots are absent.
specials = []
for c in range(128, 160):
    try:
        ch = bytes([c]).decode('cp1252')
        specials.append((ord(ch), c))
    except UnicodeDecodeError:
        pass
def rows(t):
    return "\n".join("    " + ", ".join(str(v) for v in t[i:i+16]) + "," for i in range(0, len(t), 16))
print(f"""//! Advance widths of the PDF standard fonts, in thousandths of an em, for WinAnsi codes 32 to 255.
//! Generated from Adobe's Core 14 AFM files (Helvetica.afm, Helvetica-Bold.afm, Symbol.afm, version 002.000)
//! by `docs/outils/gen_metrics.py`. Do not edit by hand. A width of 0 marks a code WinAnsi leaves undefined.

pub const HELVETICA: [u16; 224] = [
{rows(reg)}
];

pub const HELVETICA_BOLD: [u16; 224] = [
{rows(bold)}
];

/// Width of "Delta" in the Symbol font (code 68), the only glyph taken from it.
pub const SYMBOL_DELTA: u16 = {delta};

/// The WinAnsi code of a character, if the encoding has it.
pub fn winansi(ch: char) -> Option<u8> {{
    let u = ch as u32;
    match u {{
        0x20..=0x7E | 0xA0..=0xFF => Some(u as u8),
{chr(10).join(f"        0x{u:04X} => Some(0x{c:02X})," for u, c in specials)}
        _ => None,
    }}
}}""")
