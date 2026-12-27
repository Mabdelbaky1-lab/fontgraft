<div dir="rtl">

<p align="center"><img src="page/sign.svg" width="72" alt=""></p>
<h1 align="center">غرسة</h1>
<p align="center">اصنع خط البرمجة الخاص بك في المتصفح: الحروف والأيقونات والرموز الموصولة والعربية، كلٌّ من الخط الذي تفضّله.</p>
<p align="center"><b><a href="https://mabdelbaky1-lab.github.io/fontgraft/">افتح غرسة</a></b> &nbsp; <a href="README.md">English</a></p>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/pictures/computer-ar-dark.png">
  <img src="docs/pictures/computer-ar-light.png" alt="على اليمين خيارات الحروف والأيقونات والرموز الموصولة والعربية، وعلى اليسار طرفية ومحرّر بالخط الناتج.">
</picture>

- **شاهده أولًا.** موجّهك وشيفرتك بالخط الجديد مع كل نقرة، ومقارنة بخطك الحالي.
- **أربعة أنماط باسم واحد.** ويمكن أخذ المائل من خط آخر.
- **عربية تحفظ الأعمدة.** كل حرف في خانة واحدة، والحروف تبقى متصلة.
- **يقرأ الرخصة.** إن منع خطٌّ التعديل عرفت ذلك قبل التنزيل لا بعده.
- **لا يُرفع شيء.** ليس في الصفحة عنوان تُرسل إليه: انظر أول أسطر <a href="page/index.html"><code>page/index.html</code></a>.

## ما لا يستطيعه

- ترتيب العربية. الخط يصل الحروف، أما ترتيبها فعلى برنامجك. ‏Windows Terminal وGhostty وZed لا ترتّبها بعد (27 ديسمبر 2026).
- عرض الرموز الموصولة في Alacritty أو GNOME Terminal، فهما يرسمان كل رمز وحده.
- منحك حق تعديل خط مدفوع.

## ابنِه بنفسك

تحتاج إلى Rust وNode وPython 3، ولا يُحمَّل شيء غيرها.

<div dir="ltr">

```sh
./build.sh     # dist/index.html
./check.sh
```

</div>

يصنع الأمر الأول الصفحة في ملف واحد يُفتح بنقرتين، ويجري الثاني كل الفحوص: المحرّك والخطوط الناتجة والصفحة في Chrome.

والمحرّك برنامج لسطر الأوامر أيضًا. ضع الخطوط الأصلية بجانب ملف `RECIPE.json` من التنزيل، فيصنع الخطوط نفسها بايتًا ببايت:

<div dir="ltr">

```sh
cd engine && cargo build --release
target/release/fontgraft make RECIPE.json
```

</div>

طريقة عمله: <a href="engine/ENGINE.md">engine/ENGINE.md</a> (بالإنجليزية).

## الرخصة

البرنامج: <a href="LICENSE">MIT</a>. والخط الذي تصنعه يحتفظ برخص أجزائه، ونصوصها مرفقة مع التنزيل. وللخطوط والأيقونات المضمّنة رخصها الخاصة: <a href="THIRD-PARTY.md">THIRD-PARTY.md</a>.

استُعين بأدوات الذكاء الاصطناعي أثناء العمل.

</div>
