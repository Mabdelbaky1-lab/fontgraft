<div dir="rtl">

<p align="center"><img src="page/sign.svg" width="64" alt=""></p>
<h1 align="center">غرسة</h1>
<p align="center"><b>اصنع خط البرمجة الخاص بك في المتصفح:</b><br>الحروف من خط، والمائل من خط آخر، ومعهما الأيقونات والرموز الموصولة والعربية.</p>
<p align="center"><b><a href="https://mabdelbaky1-lab.github.io/fontgraft/">افتح غرسة</a></b> &nbsp;·&nbsp; <a href="README.md">English</a></p>

<p align="center"><img src="docs/pictures/line-ar.png" width="820" alt="سطر من الشيفرة بالخط الناتج، ولون كل رمز يدل على الخط الذي أُخذ منه: الأيقونة من Nerd Fonts، والحروف من Fira Code، والرموز الموصولة من JetBrains Mono، والكلمة العربية من Plex Sans Arabic."></p>

تختار الأجزاء فتراها فورًا في طرفية ومحرّر، ثم تنزّل أربعة أنماط بالاسم الذي تختاره.

- **شاهده أولًا.** يظهر موجّه الأوامر وشيفرتك بالخط الجديد بعد كل نقرة، ويمكنك مقارنته بخطك الحالي بشريط منزلق.
- **وخطوطك أيضًا.** أفلت في الصفحة ملف ‎.ttf أو ‎.otf أو ‎.woff، أو ملف ‎.zip كما نزّلته من موقع الخط.
- **الرموز الموصولة واحدًا واحدًا.** خذ <code dir="ltr">=&gt;</code> من خط، وعطّل <code dir="ltr">!=</code> إن شئت.
- **عربية تحافظ على الأعمدة.** كل حرف في خانة واحدة، وتبقى الحروف متصلة.
- **يقرأ الرخصة.** إذا كانت رخصة الخط تمنع التعديل، عرفت ذلك قبل التنزيل لا بعده.
- **لا يُرفع شيء.** يُصنع الخط على جهازك، والأسطر الأولى من <a href="page/index.html"><code>page/index.html</code></a> تمنع أي اتصال بعنوان آخر.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/pictures/computer-ar-dark.png">
  <img src="docs/pictures/computer-ar-light.png" alt="على اليمين خيارات الحروف والأيقونات والرموز الموصولة، واسم الخط وزر التنزيل. وعلى اليسار طرفية ومحرّر بالخط الناتج.">
</picture>

## ما لا يستطيع فعله

- ترتيب الحروف العربية. الخط يصل الحروف، أما ترتيبها فيتولاه برنامجك. ولا يرتّبها بعدُ Windows Terminal وGhostty وZed (27 ديسمبر 2026).
- عرض الرموز الموصولة في Alacritty أو GNOME Terminal، فكلاهما يرسم كل رمز وحده.
- منحك الحق في تعديل خط اشتريته. القرار لرخصة الخط.

## ابنِه بنفسك

تحتاج إلى Rust وNode وPython 3، ولا يُحمَّل شيء غيرها.

<div dir="ltr">

```sh
rustup target add wasm32-unknown-unknown
./build.sh     # dist/fontgraft.html
./check.sh
```

</div>

يضيف الأمر الأول الجزء الخاص بالويب من Rust، ويكفي تنفيذه مرة واحدة. ويصنع الثاني الصفحة في ملف واحد يُفتح بنقرتين. ويُجري الثالث كل الفحوص: النصوص والرخص والمحرّك والخطوط الناتجة والصفحة في Chrome.

والمحرّك برنامج لسطر الأوامر أيضًا. ضع الخطوط الأصلية بجانب ملف `RECIPE.json` الذي تجده في التنزيل، فيصنع لك الخطوط نفسها دون أي اختلاف:

<div dir="ltr">

```sh
cd engine && cargo build --release
target/release/fontgraft make RECIPE.json
```

</div>

طريقة عمله: <a href="engine/ENGINE.md">engine/ENGINE.md</a> (بالإنجليزية).

## الرخصة

البرنامج: <a href="LICENSE">MIT</a>. والخط الذي تصنعه يحتفظ برخص أجزائه، ونصوصها مرفقة مع التنزيل. وللخطوط والأيقونات المضمّنة رخصها الخاصة: <a href="THIRD-PARTY.md">THIRD-PARTY.md</a>. هل أنت صاحب أحد هذه الخطوط ووجدت خطأ؟ <a href="https://github.com/mabdelbaky1-lab/fontgraft/issues">راسلنا هنا</a>.

استُعين بأدوات الذكاء الاصطناعي أثناء العمل.

</div>
