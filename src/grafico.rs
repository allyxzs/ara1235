use crate::nucleo::demo;
pub fn grafico_svg() -> String {
    let r = demo(); let h = 90 + r.items.len() * 52;
    let mut s = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"640\" height=\"{h}\" viewBox=\"0 0 640 {h}\">\n<rect width=\"640\" height=\"{h}\" fill=\"#200a10\"/>\n<text x=\"24\" y=\"40\" fill=\"#ffffff\" font-size=\"20\" font-weight=\"bold\">ARA 1235 · urgency score per work order</text>\n");
    for (i, it) in r.items.iter().enumerate() {
        let y = 70 + i * 52;
        s += &format!("<text x=\"24\" y=\"{}\" fill=\"#f4f1f8\" font-size=\"14\">{} {}</text><rect x=\"24\" y=\"{}\" width=\"520\" height=\"14\" rx=\"7\" fill=\"#ffffff22\"/><rect x=\"24\" y=\"{}\" width=\"{:.1}\" height=\"14\" rx=\"7\" fill=\"#c2334e\"/><text x=\"556\" y=\"{}\" fill=\"#e8a13a\" font-size=\"14\" font-weight=\"bold\">{}</text>\n",
            y + 16, it.id, it.name, y + 24, y + 24, 520.0 * it.score / 100.0, y + 36, it.score);
    }
    s + "</svg>\n"
}
