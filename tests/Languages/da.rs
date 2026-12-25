//! Danish draft. One reader has answered questions about the wording; the exact texts here are not approved one by one.
//! Formulas 1-48 are LaTeX converted with latex2mathml; the rest are hand-written MathML.
use crate::common::*;
use anyhow::Result;

/// Purpose: \frac{1}{2} + \frac{3}{4}
#[test]
fn formula_01() -> Result<()> {
    let expr = r#"<math xmlns="http://www.w3.org/1998/Math/MathML" display="inline"><mrow><mfrac><mrow><mn>1</mn></mrow><mrow><mn>2</mn></mrow></mfrac><mo>&#x0002B;</mo><mfrac><mrow><mn>3</mn></mrow><mrow><mn>4</mn></mrow></mfrac></mrow></math>"#;
    // AI-generated -- needs review by a native Danish speaker.
    return test("da", "ClearSpeak", expr, "en halv plus 3 fjerdedele");
}

/// Purpose: 3,14 \cdot 2
#[test]
fn formula_02() -> Result<()> {
    let expr = r#"<math xmlns="http://www.w3.org/1998/Math/MathML" display="inline"><mrow><mn>3</mn><mo>&#x0002C;</mo><mn>14</mn><mo>&#x000B7;</mo><mn>2</mn></mrow></math>"#;
    // AI-generated -- needs review by a native Danish speaker.
    return test("da", "ClearSpeak", expr, "3,14 gange 2");
}

/// Purpose: 3{,}14 \cdot 2
#[test]
fn formula_03() -> Result<()> {
    let expr = r#"<math xmlns="http://www.w3.org/1998/Math/MathML" display="inline"><mrow><mn>3</mn><mrow><mo>&#x0002C;</mo></mrow><mn>14</mn><mo>&#x000B7;</mo><mn>2</mn></mrow></math>"#;
    // AI-generated -- needs review by a native Danish speaker.
    return test("da", "ClearSpeak", expr, "3,14 gange 2");
}

/// Purpose: 1.250,50 + 3
#[test]
fn formula_04() -> Result<()> {
    let expr = r#"<math xmlns="http://www.w3.org/1998/Math/MathML" display="inline"><mrow><mn>1.250</mn><mo>&#x0002C;</mo><mn>50</mn><mo>&#x0002B;</mo><mn>3</mn></mrow></math>"#;
    // AI-generated -- needs review by a native Danish speaker.
    return test("da", "ClearSpeak", expr, "1250,50, plus 3");
}

/// Purpose: 12\,500 + 3
#[test]
fn formula_05() -> Result<()> {
    let expr = r#"<math xmlns="http://www.w3.org/1998/Math/MathML" display="inline"><mrow><mn>12</mn><mspace width="0.167em" /><mn>500</mn><mo>&#x0002B;</mo><mn>3</mn></mrow></math>"#;
    // AI-generated -- needs review by a native Danish speaker.
    return test("da", "ClearSpeak", expr, "12500 plus 3");
}

/// Purpose: x^{2} + 3x - 4 = 0
#[test]
fn formula_06() -> Result<()> {
    let expr = r#"<math xmlns="http://www.w3.org/1998/Math/MathML" display="inline"><mrow><msup><mi>x</mi><mrow><mn>2</mn></mrow></msup><mo>&#x0002B;</mo><mn>3</mn><mi>x</mi><mo>&#x02212;</mo><mn>4</mn><mo>&#x0003D;</mo><mn>0</mn></mrow></math>"#;
    // AI-generated -- needs review by a native Danish speaker.
    return test("da", "ClearSpeak", expr, "x i anden plus 3 x minus 4; er lig med 0");
}

/// Purpose: \sqrt[3]{x} + \sqrt{2}
#[test]
fn formula_07() -> Result<()> {
    let expr = r#"<math xmlns="http://www.w3.org/1998/Math/MathML" display="inline"><mrow><mroot><mrow><mi>x</mi></mrow><mn>3</mn></mroot><mo>&#x0002B;</mo><msqrt><mrow><mn>2</mn></mrow></msqrt></mrow></math>"#;
    // AI-generated -- needs review by a native Danish speaker.
    return test("da", "ClearSpeak", expr, "kubikroden af x, plus kvadratroden af 2");
}

/// Purpose: x = \frac{-b \pm \sqrt{b^2 - 4ac}}{2a}
#[test]
fn formula_08() -> Result<()> {
    let expr = r#"<math xmlns="http://www.w3.org/1998/Math/MathML" display="inline"><mrow><mi>x</mi><mo>&#x0003D;</mo><mfrac><mrow><mo>&#x02212;</mo><mi>b</mi><mi>&#x000B1;</mi><msqrt><mrow><msup><mi>b</mi><mn>2</mn></msup><mo>&#x02212;</mo><mn>4</mn><mi>a</mi><mi>c</mi></mrow></msqrt></mrow><mrow><mn>2</mn><mi>a</mi></mrow></mfrac></mrow></math>"#;
    // AI-generated -- needs review by a native Danish speaker.
    return test("da", "ClearSpeak", expr, "x er lig med; brøken med tæller; minus b plus minus; kvadratroden af b i anden minus 4 a c; og nævner 2 a");
}

/// Purpose: f(x) = \sin(x) + \ln x
#[test]
fn formula_09() -> Result<()> {
    let expr = r#"<math xmlns="http://www.w3.org/1998/Math/MathML" display="inline"><mrow><mi>f</mi><mo stretchy="false">&#x00028;</mo><mi>x</mi><mo stretchy="false">&#x00029;</mo><mo>&#x0003D;</mo><mi>sin</mi><mo stretchy="false">&#x00028;</mo><mi>x</mi><mo stretchy="false">&#x00029;</mo><mo>&#x0002B;</mo><mi>ln</mi><mi>x</mi></mrow></math>"#;
    // AI-generated -- needs review by a native Danish speaker.
    return test("da", "ClearSpeak", expr, "f af x er lig med, sinus af x plus l n af x");
}

/// Purpose: f'(x) = 2x
#[test]
fn formula_10() -> Result<()> {
    let expr = r#"<math xmlns="http://www.w3.org/1998/Math/MathML" display="inline"><mrow><msup><mi>f</mi><mi>&#x02032;</mi></msup><mo stretchy="false">&#x00028;</mo><mi>x</mi><mo stretchy="false">&#x00029;</mo><mo>&#x0003D;</mo><mn>2</mn><mi>x</mi></mrow></math>"#;
    // AI-generated -- needs review by a native Danish speaker.
    return test("da", "ClearSpeak", expr, "f mærke, x, er lig med 2 x");
}

/// Purpose: \frac{dy}{dx} = 3
#[test]
fn formula_11() -> Result<()> {
    let expr = r#"<math xmlns="http://www.w3.org/1998/Math/MathML" display="inline"><mrow><mfrac><mrow><mi>d</mi><mi>y</mi></mrow><mrow><mi>d</mi><mi>x</mi></mrow></mfrac><mo>&#x0003D;</mo><mn>3</mn></mrow></math>"#;
    // AI-generated -- needs review by a native Danish speaker.
    return test("da", "ClearSpeak", expr, "den afledede af y, med hensyn til x, er lig med 3");
}

/// Purpose: \int_{0}^{1} x^2 \, dx
#[test]
fn formula_12() -> Result<()> {
    let expr = r#"<math xmlns="http://www.w3.org/1998/Math/MathML" display="inline"><mrow><msubsup><mo>&#x0222B;</mo><mrow><mn>0</mn></mrow><mrow><mn>1</mn></mrow></msubsup><msup><mi>x</mi><mn>2</mn></msup><mspace width="0.167em" /><mi>d</mi><mi>x</mi></mrow></math>"#;
    // AI-generated -- needs review by a native Danish speaker.
    return test("da", "ClearSpeak", expr, "integralet fra 0, til 1, af; x i anden d x");
}

/// Purpose: \lim_{x \to 0} \frac{\sin x}{x} = 1
#[test]
fn formula_13() -> Result<()> {
    let expr = r#"<math xmlns="http://www.w3.org/1998/Math/MathML" display="inline"><mrow><msub><mo>lim</mo><mrow><mi>x</mi><mo>&#x02192;</mo><mn>0</mn></mrow></msub><mfrac><mrow><mi>sin</mi><mi>x</mi></mrow><mrow><mi>x</mi></mrow></mfrac><mo>&#x0003D;</mo><mn>1</mn></mrow></math>"#;
    // AI-generated -- needs review by a native Danish speaker.
    return test("da", "ClearSpeak", expr, "grænseværdien af sinus x divideret med x; for x gående mod 0; er lig med 1");
}

/// Purpose: \sum_{i=1}^{n} i
#[test]
fn formula_14() -> Result<()> {
    let expr = r#"<math xmlns="http://www.w3.org/1998/Math/MathML" display="inline"><mrow><msubsup><mo>&#x02211;</mo><mrow><mi>i</mi><mo>&#x0003D;</mo><mn>1</mn></mrow><mrow><mi>n</mi></mrow></msubsup><mi>i</mi></mrow></math>"#;
    // AI-generated -- needs review by a native Danish speaker.
    return test("da", "ClearSpeak", expr, "summen over i, fra 1, til n, af i");
}

/// Purpose: 5\ \mathrm{cm}^2
#[test]
fn formula_15() -> Result<()> {
    let expr = r#"<math xmlns="http://www.w3.org/1998/Math/MathML" display="inline"><mrow><mn>5</mn><mtext>&#x000A0;</mtext><msup><mrow><mi mathvariant="normal">c</mi><mi mathvariant="normal">m</mi></mrow><mn>2</mn></msup></mrow></math>"#;
    // AI-generated -- needs review by a native Danish speaker.
    return test("da", "ClearSpeak", expr, "5 c m i anden");
}

/// Purpose: 5 \text{ km/t}
#[test]
fn formula_16() -> Result<()> {
    let expr = r#"<math xmlns="http://www.w3.org/1998/Math/MathML" display="inline"><mrow><mn>5</mn><mtext>&#x000A0;km/t</mtext></mrow></math>"#;
    // AI-generated -- needs review by a native Danish speaker.
    return test("da", "ClearSpeak", expr, "5 km/t");
}

/// Purpose: \text{areal} = l \cdot b
#[test]
fn formula_17() -> Result<()> {
    let expr = r#"<math xmlns="http://www.w3.org/1998/Math/MathML" display="inline"><mrow><mtext>areal</mtext><mo>&#x0003D;</mo><mi>l</mi><mo>&#x000B7;</mo><mi>b</mi></mrow></math>"#;
    // AI-generated -- needs review by a native Danish speaker.
    return test("da", "ClearSpeak", expr, "areal er lig med l gange b");
}

/// Purpose: \vec{a} \cdot \vec{b}
#[test]
fn formula_18() -> Result<()> {
    let expr = r#"<math xmlns="http://www.w3.org/1998/Math/MathML" display="inline"><mrow><mover><mrow><mi>a</mi></mrow><mo stretchy="true">&#x02192;</mo></mover><mo>&#x000B7;</mo><mover><mrow><mi>b</mi></mrow><mo stretchy="true">&#x02192;</mo></mover></mrow></math>"#;
    // AI-generated -- needs review by a native Danish speaker.
    return test("da", "ClearSpeak", expr, "vektor a, prik vektor b");
}

/// Purpose: \overrightarrow{AB}
#[test]
fn formula_19() -> Result<()> {
    let expr = r#"<math xmlns="http://www.w3.org/1998/Math/MathML" display="inline"><mrow><mover><mrow><mi>A</mi><mi>B</mi></mrow><mo>&#x02192;</mo></mover></mrow></math>"#;
    // AI-generated -- needs review by a native Danish speaker.
    return test("da", "ClearSpeak", expr, "vektor store a b");
}

/// Purpose: \begin{pmatrix} 1 \\ 2 \end{pmatrix}
#[test]
fn formula_20() -> Result<()> {
    let expr = r#"<math xmlns="http://www.w3.org/1998/Math/MathML" display="inline"><mrow><mo>&#x00028;</mo><mtable><mtr><mtd><mn>1</mn></mtd></mtr><mtr><mtd><mn>2</mn></mtd></mtr></mtable><mo>&#x00029;</mo></mrow></math>"#;
    // AI-generated -- needs review by a native Danish speaker.
    return test("da", "ClearSpeak", expr, "2 gange 1 søjlematrix; 1; 2");
}

/// Purpose: \begin{cases} x + y = 5 \\ x - y = 1 \end{cases}
#[test]
fn formula_21() -> Result<()> {
    let expr = r#"<math xmlns="http://www.w3.org/1998/Math/MathML" display="inline"><mrow><mrow><mo stretchy="true" fence="true" form="prefix">&#x0007B;</mo><mtable><mtr><mtd columnalign="left"><mi>x</mi><mo>&#x0002B;</mo><mi>y</mi><mo>&#x0003D;</mo><mn>5</mn></mtd></mtr><mtr><mtd columnalign="left"><mi>x</mi><mo>&#x02212;</mo><mi>y</mi><mo>&#x0003D;</mo><mn>1</mn></mtd></mtr></mtable></mrow></mrow></math>"#;
    // AI-generated -- needs review by a native Danish speaker.
    return test("da", "ClearSpeak", expr, "2 tilfælde; tilfælde 1; x plus y, er lig med 5; tilfælde 2; x minus y, er lig med 1");
}

/// Purpose: x \in ]0;1]
#[test]
fn formula_22() -> Result<()> {
    let expr = r#"<math xmlns="http://www.w3.org/1998/Math/MathML" display="inline"><mrow><mi>x</mi><mo>&#x02208;</mo><mo stretchy="false">]</mo><mn>0</mn><mi>;</mi><mn>1</mn><mo stretchy="false">]</mo></mrow></math>"#;
    // AI-generated -- needs review by a native Danish speaker.
    return test("da", "ClearSpeak", expr, "x i, slut firkantet parentes, 0; semikolon 1; slut firkantet parentes");
}

/// Purpose: A \cup B \subseteq \mathbb{R}
#[test]
fn formula_23() -> Result<()> {
    let expr = r#"<math xmlns="http://www.w3.org/1998/Math/MathML" display="inline"><mrow><mi>A</mi><mo>&#x0222A;</mo><mi>B</mi><mo>&#x02286;</mo><mi>&#x0211D;</mi></mrow></math>"#;
    // AI-generated -- needs review by a native Danish speaker.
    return test("da", "ClearSpeak", expr, "foreningsmængden af stort a og stort b; er en delmængde af, de reelle tal");
}

/// Purpose: \mathrm{H_2O}
#[test]
fn formula_24() -> Result<()> {
    let expr = r#"<math xmlns="http://www.w3.org/1998/Math/MathML" display="inline"><mrow><mrow><msub><mi mathvariant="normal">H</mi><mn>2</mn></msub><mi mathvariant="normal">O</mi></mrow></mrow></math>"#;
    // AI-generated -- needs review by a native Danish speaker.
    return test("da", "ClearSpeak", expr, "h 2 o");
}

/// Purpose: \hat{y} = a + bx
#[test]
fn formula_25() -> Result<()> {
    let expr = r#"<math xmlns="http://www.w3.org/1998/Math/MathML" display="inline"><mrow><mover accent="true"><mrow><mi>y</mi></mrow><mo>&#x0005E;</mo></mover><mo>&#x0003D;</mo><mi>a</mi><mo>&#x0002B;</mo><mi>b</mi><mi>x</mi></mrow></math>"#;
    // AI-generated -- needs review by a native Danish speaker.
    return test("da", "ClearSpeak", expr, "y hat, er lig med, a plus b x");
}

/// Purpose: \left| x \right| \le 3
#[test]
fn formula_26() -> Result<()> {
    let expr = r#"<math xmlns="http://www.w3.org/1998/Math/MathML" display="inline"><mrow><mrow><mo stretchy="true" fence="true" form="prefix">&#x0007C;</mo><mi>x</mi><mo stretchy="true" fence="true" form="postfix">&#x0007C;</mo></mrow><mo>&#x02264;</mo><mn>3</mn></mrow></math>"#;
    // AI-generated -- needs review by a native Danish speaker.
    return test("da", "ClearSpeak", expr, "den numeriske værdi af x; er mindre end eller lig med 3");
}

/// Purpose: 25\,\%
#[test]
fn formula_27() -> Result<()> {
    let expr = r#"<math xmlns="http://www.w3.org/1998/Math/MathML" display="inline"><mrow><mn>25</mn><mspace width="0.167em" /><mi>&#x00025;</mi></mrow></math>"#;
    // AI-generated -- needs review by a native Danish speaker.
    return test("da", "ClearSpeak", expr, "25 procent");
}

/// Purpose: \angle A = 45^{\circ}
#[test]
fn formula_28() -> Result<()> {
    let expr = r#"<math xmlns="http://www.w3.org/1998/Math/MathML" display="inline"><mrow><mo>&#x02220;</mo><mi>A</mi><mo>&#x0003D;</mo><msup><mn>45</mn><mrow><mo>&#x02218;</mo></mrow></msup></mrow></math>"#;
    // AI-generated -- needs review by a native Danish speaker.
    return test("da", "ClearSpeak", expr, "vinkel a er lig med 45 grader");
}

/// Purpose: P(X \geq 2) = 0,05
#[test]
fn formula_29() -> Result<()> {
    let expr = r#"<math xmlns="http://www.w3.org/1998/Math/MathML" display="inline"><mrow><mi>P</mi><mo stretchy="false">&#x00028;</mo><mi>X</mi><mo>&#x02265;</mo><mn>2</mn><mo stretchy="false">&#x00029;</mo><mo>&#x0003D;</mo><mn>0</mn><mo>&#x0002C;</mo><mn>05</mn></mrow></math>"#;
    // AI-generated -- needs review by a native Danish speaker.
    return test("da", "ClearSpeak", expr, "stort p; startparentes; stort x er større end eller lig med 2; slutparentes; er lig med 0,05");
}

/// Purpose: \binom{5}{2}
#[test]
fn formula_30() -> Result<()> {
    let expr = r#"<math xmlns="http://www.w3.org/1998/Math/MathML" display="inline"><mrow><mo minsize="2.047em" maxsize="2.047em">&#x00028;</mo><mfrac linethickness="0"><mrow><mn>5</mn></mrow><mrow><mn>2</mn></mrow></mfrac><mo minsize="2.047em" maxsize="2.047em">&#x00029;</mo></mrow></math>"#;
    // AI-generated -- needs review by a native Danish speaker.
    return test("da", "ClearSpeak", expr, "5 over 2");
}

/// Purpose: \log_{10}(100) = 2
#[test]
fn formula_31() -> Result<()> {
    let expr = r#"<math xmlns="http://www.w3.org/1998/Math/MathML" display="inline"><mrow><msub><mi>log</mi><mrow><mn>10</mn></mrow></msub><mo stretchy="false">&#x00028;</mo><mn>100</mn><mo stretchy="false">&#x00029;</mo><mo>&#x0003D;</mo><mn>2</mn></mrow></math>"#;
    // AI-generated -- needs review by a native Danish speaker.
    return test("da", "ClearSpeak", expr, "logaritmen med grundtal 10; til 100; er lig med 2");
}

/// Purpose: \sin^{-1}(0,5)
#[test]
fn formula_32() -> Result<()> {
    let expr = r#"<math xmlns="http://www.w3.org/1998/Math/MathML" display="inline"><mrow><msup><mi>sin</mi><mrow><mo>&#x02212;</mo><mn>1</mn></mrow></msup><mo stretchy="false">&#x00028;</mo><mn>0</mn><mo>&#x0002C;</mo><mn>5</mn><mo stretchy="false">&#x00029;</mo></mrow></math>"#;
    // AI-generated -- needs review by a native Danish speaker.
    return test("da", "ClearSpeak", expr, "invers sinus af; startparentes; 0 komma, 5; slutparentes");
}

/// Purpose: a \times 10^{-3}
#[test]
fn formula_33() -> Result<()> {
    let expr = r#"<math xmlns="http://www.w3.org/1998/Math/MathML" display="inline"><mrow><mi>a</mi><mo>&#x000D7;</mo><msup><mn>10</mn><mrow><mo>&#x02212;</mo><mn>3</mn></mrow></msup></mrow></math>"#;
    // AI-generated -- needs review by a native Danish speaker.
    return test("da", "ClearSpeak", expr, "a gange 10 opløftet til minus 3");
}

/// Purpose: \operatorname{Var}(X)
#[test]
fn formula_34() -> Result<()> {
    let expr = r#"<math xmlns="http://www.w3.org/1998/Math/MathML" display="inline"><mrow><mo>Var</mo><mo stretchy="false">&#x00028;</mo><mi>X</mi><mo stretchy="false">&#x00029;</mo></mrow></math>"#;
    // AI-generated -- needs review by a native Danish speaker.
    return test("da", "ClearSpeak", expr, "Var stort x");
}

/// Purpose: \begin{align*} 2x &= 5 \\ x &= 2 \end{align*}
#[test]
fn formula_35() -> Result<()> {
    let expr = r#"<math xmlns="http://www.w3.org/1998/Math/MathML" display="inline"><mrow><mtable displaystyle="true" rowspacing="3pt" columnspacing="0em 2em"><mtr><mtd columnalign="right"><mn>2</mn><mi>x</mi></mtd><mtd columnalign="left"><mi /><mo>&#x0003D;</mo><mn>5</mn></mtd></mtr><mtr><mtd columnalign="right"><mi>x</mi></mtd><mtd columnalign="left"><mi /><mo>&#x0003D;</mo><mn>2</mn></mtd></mtr></mtable></mrow></math>"#;
    // AI-generated -- needs review by a native Danish speaker.
    return test("da", "ClearSpeak", expr, "2 rækker; række 1; 2 x er lig med 5; række 2; x er lig med 2");
}

/// Purpose: \begin{align} 2x &= 5 \\ x &= 2 \end{align}
#[test]
fn formula_36() -> Result<()> {
    let expr = r#"<math xmlns="http://www.w3.org/1998/Math/MathML" display="inline"><mrow><mtable displaystyle="true" rowspacing="3pt" columnspacing="0em 2em"><mtr><mtd columnalign="right"><mn>2</mn><mi>x</mi></mtd><mtd columnalign="left"><mi /><mo>&#x0003D;</mo><mn>5</mn></mtd><mtd><mtext>(1)</mtext></mtd></mtr><mtr><mtd columnalign="right"><mi>x</mi></mtd><mtd columnalign="left"><mi /><mo>&#x0003D;</mo><mn>2</mn></mtd><mtd><mtext>(2)</mtext></mtd></mtr></mtable></mrow></math>"#;
    // AI-generated -- needs review by a native Danish speaker.
    return test("da", "ClearSpeak", expr, "2 rækker; række 1; 2 x er lig med 5 gange 1; række 2; x er lig med 2 gange 2");
}

/// Purpose: \begin{array}{rcl} 2x &=& 5 \\ x &=& 2 \end{array}
#[test]
fn formula_37() -> Result<()> {
    let expr = r#"<math xmlns="http://www.w3.org/1998/Math/MathML" display="inline"><mrow><mtable><mtr><mtd columnalign="right"><mn>2</mn><mi>x</mi></mtd><mtd columnalign="center"><mo>&#x0003D;</mo></mtd><mtd columnalign="left"><mn>5</mn></mtd></mtr><mtr><mtd columnalign="right"><mi>x</mi></mtd><mtd columnalign="center"><mo>&#x0003D;</mo></mtd><mtd columnalign="left"><mn>2</mn></mtd></mtr></mtable></mrow></math>"#;
    // AI-generated -- needs review by a native Danish speaker.
    return test("da", "ClearSpeak", expr, "2 rækker; række 1; 2 x er lig med 5; række 2; x er lig med 2");
}

/// Purpose: \begin{split} 2x &= 5 \\ x &= 2 \end{split}
#[test]
fn formula_38() -> Result<()> {
    let expr = r#"<math xmlns="http://www.w3.org/1998/Math/MathML" display="inline"><mrow><mtable displaystyle="true" columnspacing="0em" rowspacing="3pt"><mtr><mtd columnalign="right"><mn>2</mn><mi>x</mi></mtd><mtd columnalign="left"><mi /><mo>&#x0003D;</mo><mn>5</mn></mtd></mtr><mtr><mtd columnalign="right"><mi>x</mi></mtd><mtd columnalign="left"><mi /><mo>&#x0003D;</mo><mn>2</mn></mtd></mtr></mtable></mrow></math>"#;
    // AI-generated -- needs review by a native Danish speaker.
    return test("da", "ClearSpeak", expr, "2 rækker; række 1; 2 x er lig med 5; række 2; x er lig med 2");
}

/// Purpose: \begin{gathered} x=1 \\ y=2 \end{gathered}
#[test]
fn formula_39() -> Result<()> {
    let expr = r#"<math xmlns="http://www.w3.org/1998/Math/MathML" display="inline"><mrow><mrow><mi>x</mi><mo>&#x0003D;</mo><mn>1</mn><mspace linebreak="newline" /><mi>y</mi><mo>&#x0003D;</mo><mn>2</mn></mrow></mrow></math>"#;
    // AI-generated -- needs review by a native Danish speaker.
    return test("da", "ClearSpeak", expr, "x er lig med 1 y er lig med 2");
}

/// Purpose: \begin{matrix} 1 & 2 \\ 3 & 4 \end{matrix}
#[test]
fn formula_40() -> Result<()> {
    let expr = r#"<math xmlns="http://www.w3.org/1998/Math/MathML" display="inline"><mrow><mtable><mtr><mtd><mn>1</mn></mtd><mtd><mn>2</mn></mtd></mtr><mtr><mtd><mn>3</mn></mtd><mtd><mn>4</mn></mtd></mtr></mtable></mrow></math>"#;
    // AI-generated -- needs review by a native Danish speaker.
    return test("da", "ClearSpeak", expr, "tabel med 2 rækker og 2 søjler; række 1; søjle 1; 1, søjle 2; 2; række 2; søjle 1; 3, søjle 2; 4");
}

/// Purpose: \begin{cases} x & x>0 \\ -x & x<0 \end{cases}
#[test]
fn formula_41() -> Result<()> {
    let expr = r#"<math xmlns="http://www.w3.org/1998/Math/MathML" display="inline"><mrow><mrow><mo stretchy="true" fence="true" form="prefix">&#x0007B;</mo><mtable><mtr><mtd columnalign="left"><mi>x</mi></mtd><mtd columnalign="left"><mi>x</mi><mo>&#x0003E;</mo><mn>0</mn></mtd></mtr><mtr><mtd columnalign="left"><mo>&#x02212;</mo><mi>x</mi></mtd><mtd columnalign="left"><mi>x</mi><mo>&#x0003C;</mo><mn>0</mn></mtd></mtr></mtable></mrow></mrow></math>"#;
    // AI-generated -- needs review by a native Danish speaker.
    return test("da", "ClearSpeak", expr, "2 tilfælde; tilfælde 1; x x er større end 0; tilfælde 2; minus x x er mindre end 0");
}

/// Purpose: x \\ y
#[test]
fn formula_42() -> Result<()> {
    let expr = r#"<math xmlns="http://www.w3.org/1998/Math/MathML" display="inline"><mrow><mi>x</mi><mspace linebreak="newline" /><mi>y</mi></mrow></math>"#;
    // AI-generated -- needs review by a native Danish speaker.
    return test("da", "ClearSpeak", expr, "x y");
}

/// Purpose: a \tag{1}
#[test]
fn formula_43() -> Result<()> {
    let expr = r#"<math xmlns="http://www.w3.org/1998/Math/MathML" display="inline"><mrow><mi>a</mi><mtext>(1)</mtext></mrow></math>"#;
    // AI-generated -- needs review by a native Danish speaker.
    return test("da", "ClearSpeak", expr, "a af 1");
}

/// Purpose: \underline{x}
#[test]
fn formula_44() -> Result<()> {
    let expr = r#"<math xmlns="http://www.w3.org/1998/Math/MathML" display="inline"><mrow><munder><mrow><mi>x</mi></mrow><mo accent="true">&#x02015;</mo></munder></mrow></math>"#;
    // AI-generated -- needs review by a native Danish speaker.
    return test("da", "ClearSpeak", expr, "x, med streg under");
}

/// Purpose: \Leftrightarrow x=2
#[test]
fn formula_45() -> Result<()> {
    let expr = r#"<math xmlns="http://www.w3.org/1998/Math/MathML" display="inline"><mrow><mo>&#x021D4;</mo><mi>x</mi><mo>&#x0003D;</mo><mn>2</mn></mrow></math>"#;
    // AI-generated -- needs review by a native Danish speaker.
    return test("da", "ClearSpeak", expr, "er ensbetydende med x, er lig med 2");
}

/// Purpose: \dfrac{1}{2}
#[test]
fn formula_46() -> Result<()> {
    let expr = r#"<math xmlns="http://www.w3.org/1998/Math/MathML" display="inline"><mrow><mstyle displaystyle="true" scriptlevel="0"><mfrac><mrow><mn>1</mn></mrow><mrow><mn>2</mn></mrow></mfrac></mstyle></mrow></math>"#;
    // AI-generated -- needs review by a native Danish speaker.
    return test("da", "ClearSpeak", expr, "en halv");
}

/// Purpose: 50\,\text{kr.}
#[test]
fn formula_47() -> Result<()> {
    let expr = r#"<math xmlns="http://www.w3.org/1998/Math/MathML" display="inline"><mrow><mn>50</mn><mspace width="0.167em" /><mtext>kr.</mtext></mrow></math>"#;
    // AI-generated -- needs review by a native Danish speaker.
    return test("da", "ClearSpeak", expr, "50 kroner");
}

/// Purpose: x \approx 2,5
#[test]
fn formula_48() -> Result<()> {
    let expr = r#"<math xmlns="http://www.w3.org/1998/Math/MathML" display="inline"><mrow><mi>x</mi><mo>&#x02248;</mo><mn>2</mn><mo>&#x0002C;</mo><mn>5</mn></mrow></math>"#;
    // AI-generated -- needs review by a native Danish speaker.
    return test("da", "ClearSpeak", expr, "x er tilnærmelsesvis lig med, 2,5");
}

/// Purpose: halvåbent interval
#[test]
fn formula_49() -> Result<()> {
    let expr = r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mrow intent="open-closed-interval($a,$b)"><mo>]</mo><mn arg="a">0</mn><mo>;</mo><mn arg="b">1</mn><mo>]</mo></mrow></math>"#;
    // AI-generated -- needs review by a native Danish speaker.
    return test("da", "ClearSpeak", expr, "det halvåbne interval fra 0 til og med 1");
}

/// Purpose: enhed med eksponent
#[test]
fn formula_50() -> Result<()> {
    let expr = r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mn>5</mn><mo>&#x2062;</mo><msup><mi mathvariant="normal">cm</mi><mn>2</mn></msup></math>"#;
    // AI-generated -- needs review by a native Danish speaker.
    return test("da", "ClearSpeak", expr, "5 kvadrat centi-meter");
}

/// Purpose: km/t
#[test]
fn formula_51() -> Result<()> {
    let expr = r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mn>5</mn><mo>&#x2062;</mo><mfrac bevelled="true"><mi mathvariant="normal">km</mi><mi mathvariant="normal">t</mi></mfrac></math>"#;
    // AI-generated -- needs review by a native Danish speaker.
    return test("da", "ClearSpeak", expr, "5 kilo-meter per time");
}

/// Purpose: et kilogram
#[test]
fn formula_52() -> Result<()> {
    let expr = r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mn>1</mn><mo>&#x2062;</mo><mi mathvariant="normal">kg</mi></math>"#;
    // AI-generated -- needs review by a native Danish speaker.
    return test("da", "ClearSpeak", expr, "et kilo-gram");
}

/// Purpose: kroner
#[test]
fn formula_53() -> Result<()> {
    let expr = r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mn>5</mn><mo>&#x2062;</mo><mi>kr</mi></math>"#;
    // AI-generated -- needs review by a native Danish speaker.
    return test("da", "ClearSpeak", expr, "5 kroner");
}

/// Purpose: decimaltal i parentes
#[test]
fn formula_54() -> Result<()> {
    let expr = r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mi>f</mi><mo>(</mo><mn>1,5</mn><mo>)</mo></math>"#;
    // AI-generated -- needs review by a native Danish speaker.
    return test("da", "ClearSpeak", expr, "f af 1,5");
}

/// Purpose: partielt afledet
#[test]
fn formula_55() -> Result<()> {
    let expr = r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mfrac><mrow><mo>∂</mo><mi>f</mi></mrow><mrow><mo>∂</mo><mi>x</mi></mrow></mfrac></math>"#;
    // AI-generated -- needs review by a native Danish speaker.
    return test("da", "ClearSpeak", expr, "brøken med tæller; partielt afledet f; og nævner partielt afledet x");
}

/// Purpose: blandet partielt afledet
#[test]
fn formula_56() -> Result<()> {
    let expr = r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mfrac><mrow><msup><mo>∂</mo><mn>2</mn></msup><mi>f</mi></mrow><mrow><mo>∂</mo><mi>x</mi><mo>∂</mo><mi>y</mi></mrow></mfrac></math>"#;
    // AI-generated -- needs review by a native Danish speaker.
    return test("da", "ClearSpeak", expr, "brøken med tæller; partielt afledet i anden f; og nævner partielt afledet x, partielt afledet y");
}

/// Purpose: mængde med betingelse
#[test]
fn formula_57() -> Result<()> {
    let expr = r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mo>{</mo><mrow><mi>x</mi><mo>∈</mo><mi>ℤ</mi></mrow><mo>|</mo><mi>x</mi><mo>></mo><mn>5</mn><mo>}</mo></math>"#;
    // AI-generated -- needs review by a native Danish speaker.
    return test("da", "ClearSpeak", expr, "mængden af alle x i de hele tal hvor x er større end 5");
}

/// Purpose: blandet tal
#[test]
fn formula_58() -> Result<()> {
    let expr = r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mn>2</mn><mfrac><mn>1</mn><mn>2</mn></mfrac></math>"#;
    // AI-generated -- needs review by a native Danish speaker.
    return test("da", "ClearSpeak", expr, "2 og en halv");
}

/// Purpose: 25. rod
#[test]
fn formula_59() -> Result<()> {
    let expr = r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mroot><mi>x</mi><mn>25</mn></mroot></math>"#;
    // AI-generated -- needs review by a native Danish speaker.
    return test("da", "ClearSpeak", expr, "tyve femte rod af x");
}

/// Purpose: fjerde potens
#[test]
fn formula_60() -> Result<()> {
    let expr = r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><msup><mi>x</mi><mn>4</mn></msup></math>"#;
    // AI-generated -- needs review by a native Danish speaker.
    return test("da", "ClearSpeak", expr, "x i fjerde");
}

/// Purpose: snit
#[test]
fn formula_61() -> Result<()> {
    let expr = r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mi>A</mi><mo>∩</mo><mi>B</mi></math>"#;
    // AI-generated -- needs review by a native Danish speaker.
    return test("da", "ClearSpeak", expr, "fællesmængden af stort a og stort b");
}

/// Purpose: medfører
#[test]
fn formula_62() -> Result<()> {
    let expr = r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mi>p</mi><mo>⇒</mo><mi>q</mi></math>"#;
    // AI-generated -- needs review by a native Danish speaker.
    return test("da", "ClearSpeak", expr, "p medfører q");
}

/// Purpose: vinkelret
#[test]
fn formula_63() -> Result<()> {
    let expr = r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mi>a</mi><mo>⊥</mo><mi>b</mi></math>"#;
    // AI-generated -- needs review by a native Danish speaker.
    return test("da", "ClearSpeak", expr, "a er vinkelret på b");
}

/// Purpose: kvantorer
#[test]
fn formula_64() -> Result<()> {
    let expr = r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mo>∀</mo><mi>x</mi><mo>∃</mo><mi>y</mi></math>"#;
    // AI-generated -- needs review by a native Danish speaker.
    return test("da", "ClearSpeak", expr, "for alle, x eksisterer der y");
}

/// The answers from the first review by a Danish reader with a university background in mathematics.
#[test]
fn reviewed_wording() -> Result<()> {
    let cases = [
        ("<msubsup><mi>x</mi><mn>1</mn><mn>2</mn></msubsup><mo>-</mo><msubsup><mi>x</mi><mn>2</mn><mn>2</mn></msubsup>", "x 1, i anden minus x 2, i anden"),
        ("<msub><mi>x</mi><mi>i</mi></msub>", "x, nedre i"),
        ("<msup><mi>x</mi><mn>25</mn></msup>", "x opløftet til 25"),
        ("<msup><mi>x</mi><mrow><mo>-</mo><mn>3</mn></mrow></msup>", "x opløftet til minus 3"),
        ("<mi>A</mi><mo>∪</mo><mi>B</mi><mo>∪</mo><mi>C</mi>", "foreningsmængden af stort a og stort b og stort c"),
        ("<mo>(</mo><mi>A</mi><mo>∩</mo><mi>B</mi><mo>)</mo><mo>∪</mo><mi>C</mi>", "foreningsmængden af, startparentes; fællesmængden af stort a og stort b; slutparentes og stort c"),
        ("<mover><mi>a</mi><mo>→</mo></mover><mo>×</mo><mover><mi>b</mi><mo>→</mo></mover>", "vektor a, kryds vektor b"),
        ("<mn>5</mn><mo>&#x2062;</mo><msup><mi mathvariant=\"normal\">m</mi><mn>3</mn></msup>", "5 kubik meter"),
        ("<mn>9</mn><mo>&#x2062;</mo><mfrac><mi mathvariant=\"normal\">m</mi><msup><mi mathvariant=\"normal\">s</mi><mn>2</mn></msup></mfrac>", "9 meter per sekund i anden"),
        ("<munder><mo>lim</mo><mrow><mi>n</mi><mo>→</mo><mi>∞</mi></mrow></munder><msub><mi>a</mi><mi>n</mi></msub>", "grænseværdien af a, nedre n; for n gående mod uendelig"),
        ("<mn>3</mn><mo>·</mo><mn>2</mn>", "3 gange 2"),
        ("<mi>△</mi><mi>A</mi><mi>B</mi><mi>C</mi>", "trekant, a b c"),
        ("<mi>Δ</mi><mi>x</mi>", "delta x"),
        ("<mo>∆</mo><mi>x</mi>", "delta x"),
        ("<mi>Δ</mi><mi>A</mi><mi>B</mi><mi>C</mi>", "trekant, a b c"),
        ("<mo>∆</mo><mi>A</mi><mi>B</mi><mi>C</mi>", "trekant, a b c"),
        ("<mi>Δ</mi><mi>A</mi><mi>B</mi>", "delta stort a stort b"),
        ("<mi>x</mi><mo>∼</mo><mi>y</mi>", "x svarer til y"),
        ("<mi>ln</mi><mo>(</mo><mi>x</mi><mo>+</mo><mn>1</mn><mo>)</mo>", "l n af; startparentes; x plus 1; slutparentes"),
    ];
    for (mathml, speech) in cases {
        let expr = format!("<math xmlns=\"http://www.w3.org/1998/Math/MathML\">{mathml}</math>");
        for style in ["ClearSpeak", "SimpleSpeak"] {
            test("da", style, &expr, speech)?;
        }
    }
    return Ok(());
}

/// Wording that depends on the listener's Verbosity setting, or on what comes before.
#[test]
fn verbosity_and_context() -> Result<()> {
    let cases = [
        ("Medium", "<msub><mi>x</mi><mn>1</mn></msub>", "x 1"),
        ("Verbose", "<msub><mi>x</mi><mn>1</mn></msub>", "x, nedre 1"),
        ("Verbose", "<mi>Δ</mi><mi>x</mi>", "stort delta x"),
        ("Verbose", "<mi>δ</mi>", "delta"),
        ("Verbose", "<mi>Δ</mi><mi>A</mi><mi>B</mi><mi>C</mi>", "trekant, stort a stort b stort c"),
        ("Verbose", "<mo>∠</mo><mi>A</mi>", "vinkel stort a"),
        ("Medium", "<mover><mrow><mi>A</mi><mi>B</mi></mrow><mo>¯</mo></mover>", "linjestykket a b"),
        ("Medium", "<mi mathvariant=\"normal\">Co</mi><msub><mi mathvariant=\"normal\">Cl</mi><mn>2</mn></msub>", "c o, c l 2"),
        ("Medium", "<mi mathvariant=\"normal\">C</mi><mi mathvariant=\"normal\">O</mi><msub><mi mathvariant=\"normal\">Cl</mi><mn>2</mn></msub>", "c, o, c l 2"),
        ("Medium", "<munderover><mo>∏</mo><mrow><mi>i</mi><mo>=</mo><mn>1</mn></mrow><mi>n</mi></munderover><mi>i</mi>", "produktet over i, fra 1, til n, af i"),
        ("Verbose", "<msubsup><mi>x</mi><mn>1</mn><mn>2</mn></msubsup>", "x, nedre 1, i anden"),
        ("Medium", "<msub><mi mathvariant=\"normal\">H</mi><mn>2</mn></msub><mi mathvariant=\"normal\">O</mi>", "h 2 o"),
        ("Verbose", "<msub><mi mathvariant=\"normal\">H</mi><mn>2</mn></msub><mi mathvariant=\"normal\">O</mi>", "stort h nedre 2; stort o"),
        ("Medium", "<mi mathvariant=\"normal\">S</mi><msubsup><mi mathvariant=\"normal\">O</mi><mn>4</mn><mrow><mn>2</mn><mo>-</mo></mrow></msubsup>", "s; o, 4, opløftet til 2 minus"),
        ("Verbose", "<mi mathvariant=\"normal\">S</mi><msubsup><mi mathvariant=\"normal\">O</mi><mn>4</mn><mrow><mn>2</mn><mo>-</mo></mrow></msubsup>", "stort s; stort o; nedre 4, opløftet til 2 minus, slut eksponent"),
        ("Medium", "<mover><mrow><mi>A</mi><mi>B</mi></mrow><mo>→</mo></mover>", "vektor store a b"),
        ("Verbose", "<mover><mrow><mi>A</mi><mi>B</mi></mrow><mo>→</mo></mover>", "vektoren fra stort a til stort b"),
        ("Medium", "<mo>∀</mo><mi>x</mi><mo>∈</mo><mi>ℝ</mi><mo>∃</mo><mi>y</mi><mo>∈</mo><mi>ℝ</mi><mo>:</mo><mi>x</mi><mo>&lt;</mo><mi>y</mi>", "for alle; x i, de reelle tal, eksisterer der, y i de reelle tal; kolon x er mindre end y"),
        ("Medium", "<mover><mi>a</mi><mo>→</mo></mover><mo>⋅</mo><mover><mi>b</mi><mo>→</mo></mover>", "vektor a, prik vektor b"),
        ("Verbose", "<mover><mi>a</mi><mo>→</mo></mover><mo>⋅</mo><mover><mi>b</mi><mo>→</mo></mover>", "vektor a, prikket med vektor b"),
        ("Medium", "<mover><mi>a</mi><mo>→</mo></mover><mo>×</mo><mover><mi>b</mi><mo>→</mo></mover>", "vektor a, kryds vektor b"),
        ("Verbose", "<mover><mi>a</mi><mo>→</mo></mover><mo>×</mo><mover><mi>b</mi><mo>→</mo></mover>", "vektor a, krydset med vektor b"),
        ("Medium", "<mi>ln</mi><mi>x</mi>", "l n af x"),
        ("Verbose", "<mi>ln</mi><mi>x</mi>", "den naturlige logaritme, til x"),
        ("Medium", "<mi>log</mi><mi>x</mi>", "log af x"),
        ("Verbose", "<mi>log</mi><mi>x</mi>", "logaritmen til x"),
        ("Medium", "<mi>ln</mi><mo>(</mo><mi>x</mi><mo>+</mo><mn>1</mn><mo>)</mo>", "l n af; startparentes; x plus 1; slutparentes"),
        ("Verbose", "<mi>ln</mi><mo>(</mo><mi>x</mi><mo>+</mo><mn>1</mn><mo>)</mo>", "den naturlige logaritme, til; startparentes; x plus 1; slutparentes"),
        ("Medium", "<msub><mi>log</mi><mn>2</mn></msub><mi>x</mi>", "logaritmen med grundtal 2; til x"),
        ("Verbose", "<msub><mi>log</mi><mn>2</mn></msub><mi>x</mi>", "logaritmen med grundtal 2; til x"),
        ("Medium", "<msup><mi>f</mi><mo>′</mo></msup><mo>(</mo><msub><mi>x</mi><mn>0</mn></msub><mo>)</mo>", "f mærke; startparentes; x 0; slutparentes"),
        ("Verbose", "<msup><mi>f</mi><mo>′</mo></msup><mo>(</mo><msub><mi>x</mi><mn>0</mn></msub><mo>)</mo>", "f mærke, af; startparentes; x, nedre 0; slutparentes"),
        ("Medium", "<mo>{</mo><mi>x</mi><mo>|</mo><mi>x</mi><mo>&gt;</mo><mn>5</mn><mo>}</mo>", "mængden af alle x hvor x er større end 5"),
        ("Verbose", "<mo>{</mo><mi>x</mi><mo>|</mo><mi>x</mi><mo>&gt;</mo><mn>5</mn><mo>}</mo>", "mængden af alle x for hvilke det gælder, at x er større end 5"),
        ("Medium", "<msub><mi>x</mi><mi>i</mi></msub>", "x, nedre i"),
        ("Verbose", "<msub><mi>x</mi><mi>i</mi></msub>", "x, nedre i"),
        ("Medium", "<mi>X</mi><mo>∼</mo><mi>N</mi><mo>(</mo><mi>μ</mi><mo>,</mo><mi>σ</mi><mo>)</mo>", "stort x følger; stort n af; startparentes; my komma, sigma; slutparentes"),
        ("Medium", "<mi>f</mi><mo>(</mo><mi>x</mi><mo>)</mo><mo>∼</mo><mi>g</mi><mo>(</mo><mi>x</mi><mo>)</mo>", "f af x svarer til g af x"),
        ("Medium", "<mo>∃</mo><mi>y</mi><mo>∀</mo><mi>x</mi>", "der eksisterer, y for alle x"),
    ];
    for (verbosity, mathml, speech) in cases {
        let expr = format!("<math xmlns=\"http://www.w3.org/1998/Math/MathML\">{mathml}</math>");
        test_prefs("da", "ClearSpeak", vec![("Verbosity", verbosity)], &expr, speech)?;
    }
    return Ok(());
}
