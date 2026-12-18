//! Generated XML warning schema. Source: wowless product xml.yaml.
//! Regenerate with tools/gen_xml_warning_schema.py.

use std::collections::HashMap;
use std::sync::OnceLock;

#[derive(Clone, Debug)]
pub struct XmlTagSchema {
    pub supertypes: Vec<&'static str>,
    pub children: Vec<&'static str>,
    pub root: bool,
    pub containment_warnings: bool,
    pub has_intrinsic_attr: bool,
    pub has_name_attr: bool,
    pub warns_looping: bool,
}

#[derive(Debug)]
pub struct XmlProductSchema {
    pub tags: HashMap<&'static str, XmlTagSchema>,
}

impl XmlProductSchema {
    pub fn tag(&self, name: &str) -> Option<&XmlTagSchema> {
        let lower = name.to_ascii_lowercase();
        self.tags.get(lower.as_str())
    }
}

const MAINLINE_DATA: &str = r#"absdimension|absdimension||
absinset|absinset||
absvalue|absvalue||
actor|actor|scripts|N
alpha|alpha,animation|keyvalues,scripts|N
anchor|anchor|offset|
anchors|anchors|anchor|
animation|animation|keyvalues,scripts|N
animationgroup|animationgroup|animation,keyvalues,scripts|NL
animations|animations|animationgroup|
archaeologydigsiteframe|archaeologydigsiteframe,frame,layoutframe|animations,attributes,forbiddenaspects,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,mixins,scripts,size|IN
attribute|attribute||N
attributes|attributes|attribute|
barcolor|barcolor,color||
bartexture|bartexture|animations,gradient,radialprogressbar,texcoords,anchors,color,keyvalues,mixins,scripts,size|N
binding|binding||TN
bindings|bindings|binding,modifiedclick|R
blingtexture|blingtexture|animations,gradient,radialprogressbar,texcoords,anchors,color,keyvalues,mixins,scripts,size|N
browser|browser,frame,layoutframe|animations,attributes,forbiddenaspects,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,mixins,scripts,size|IN
button|button,frame,layoutframe|buttonfont,buttontext,disabledtexture,highlighttexture,normaltexture,pushedtextoffset,pushedtexture,animations,attributes,forbiddenaspects,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,mixins,scripts,size|IN
buttontext|buttontext|fontheight,shadow,anchors,color,keyvalues,mixins,scripts,size|N
checkbutton|checkbutton,button,frame,layoutframe|checkedtexture,disabledcheckedtexture,buttonfont,buttontext,disabledtexture,highlighttexture,normaltexture,pushedtextoffset,pushedtexture,animations,attributes,forbiddenaspects,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,mixins,scripts,size|IN
checkedtexture|checkedtexture|animations,gradient,radialprogressbar,texcoords,anchors,color,keyvalues,mixins,scripts,size|N
checkout|checkout,frame,layoutframe|animations,attributes,forbiddenaspects,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,mixins,scripts,size|IN
cinematicmodel|cinematicmodel,frame,layoutframe|animations,attributes,forbiddenaspects,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,mixins,scripts,size|IN
color|color||
coloralphatexture|coloralphatexture|animations,gradient,radialprogressbar,texcoords,anchors,color,keyvalues,mixins,scripts,size|N
coloralphathumbtexture|coloralphathumbtexture|animations,gradient,radialprogressbar,texcoords,anchors,color,keyvalues,mixins,scripts,size|N
colorselect|colorselect,frame,layoutframe|coloralphatexture,coloralphathumbtexture,colorvaluetexture,colorvaluethumbtexture,colorwheeltexture,colorwheelthumbtexture,animations,attributes,forbiddenaspects,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,mixins,scripts,size|IN
colorvaluetexture|colorvaluetexture|animations,gradient,radialprogressbar,texcoords,anchors,color,keyvalues,mixins,scripts,size|N
colorvaluethumbtexture|colorvaluethumbtexture|animations,gradient,radialprogressbar,texcoords,anchors,color,keyvalues,mixins,scripts,size|N
colorwheeltexture|colorwheeltexture|animations,gradient,radialprogressbar,texcoords,anchors,color,keyvalues,mixins,scripts,size|N
colorwheelthumbtexture|colorwheelthumbtexture|animations,gradient,radialprogressbar,texcoords,anchors,color,keyvalues,mixins,scripts,size|N
controlpoint|controlpoint||
controlpoints|controlpoints|controlpoint|
cooldown|cooldown,frame,layoutframe|blingtexture,edgetexture,swipetexture,animations,attributes,forbiddenaspects,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,mixins,scripts,size|IN
disabledcheckedtexture|disabledcheckedtexture|animations,gradient,radialprogressbar,texcoords,anchors,color,keyvalues,mixins,scripts,size|N
disabledfont|disabledfont,buttonfont|color,shadow|N
disabledtexture|disabledtexture|animations,gradient,radialprogressbar,texcoords,anchors,color,keyvalues,mixins,scripts,size|N
dressupmodel|dressupmodel,frame,layoutframe|animations,attributes,forbiddenaspects,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,mixins,scripts,size|IN
edgetexture|edgetexture|animations,gradient,radialprogressbar,texcoords,anchors,color,keyvalues,mixins,scripts,size|N
editbox|editbox,frame,layoutframe|fontstring,highlightcolor,textinsets,animations,attributes,forbiddenaspects,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,mixins,scripts,size|IN
flipbook|flipbook,animation|keyvalues,scripts|N
fogofwarframe|fogofwarframe,frame,layoutframe|animations,attributes,forbiddenaspects,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,mixins,scripts,size|IN
font|font|color,shadow|N
fontfamily|fontfamily|member|N
fontheight|fontheight,value|absvalue|
fontstring|fontstring,layoutframe|fontheight,shadow,anchors,color,keyvalues,mixins,scripts,size|N
fontstringheader1|fontstringheader1|fontheight,shadow,anchors,color,keyvalues,mixins,scripts,size|N
fontstringheader2|fontstringheader2|fontheight,shadow,anchors,color,keyvalues,mixins,scripts,size|N
fontstringheader3|fontstringheader3|fontheight,shadow,anchors,color,keyvalues,mixins,scripts,size|N
forbiddenaspect|forbiddenaspect||
forbiddenaspects|forbiddenaspects|forbiddenaspect|
frame|frame,layoutframe|animations,attributes,forbiddenaspects,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,mixins,scripts,size|IN
frames|frames|frame|
gametooltip|gametooltip,frame,layoutframe|animations,attributes,forbiddenaspects,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,mixins,scripts,size|IN
gradient|gradient|maxcolor,mincolor|
highlightcolor|highlightcolor,color||
highlightfont|highlightfont,buttonfont|color,shadow|N
highlighttexture|highlighttexture|animations,gradient,radialprogressbar,texcoords,anchors,color,keyvalues,mixins,scripts,size|N
hitrectinsets|hitrectinsets,insets|absinset,relinset|
include|include||
keyvalue|keyvalue||
keyvalues|keyvalues|keyvalue|
layer|layer|fontstring,line,texture|
layers|layers|layer|
line|line,layoutframe|anchors,color,keyvalues,mixins,scripts,size|N
linescale|linescale,animation|origin,keyvalues,scripts|N
maskedtexture|maskedtexture||
maskedtextures|maskedtextures|maskedtexture|
masktexture|masktexture,texture,layoutframe|maskedtextures,animations,gradient,radialprogressbar,texcoords,anchors,color,keyvalues,mixins,scripts,size|N
maxcolor|maxcolor,color||
maxresize|maxresize,dimension|absdimension,reldimension|
member|member|font|
messageframe|messageframe,frame,layoutframe|fontstring,animations,attributes,forbiddenaspects,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,mixins,scripts,size|IN
mincolor|mincolor,color||
minimap|minimap,frame,layoutframe|animations,attributes,forbiddenaspects,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,mixins,scripts,size|IN
minresize|minresize,dimension|absdimension,reldimension|
mixin|mixin||
mixins|mixins|mixin|
model|model,frame,layoutframe|animations,attributes,forbiddenaspects,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,mixins,scripts,size|IN
modelscene|modelscene,frame,layoutframe|viewinsets,animations,attributes,forbiddenaspects,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,mixins,scripts,size|IN
modifiedclick|modifiedclick||
movieframe|movieframe,frame,layoutframe|animations,attributes,forbiddenaspects,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,mixins,scripts,size|IN
normalfont|normalfont,buttonfont|color,shadow|N
normaltexture|normaltexture|animations,gradient,radialprogressbar,texcoords,anchors,color,keyvalues,mixins,scripts,size|N
offscreenframe|offscreenframe,frame,layoutframe|animations,attributes,forbiddenaspects,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,mixins,scripts,size|IN
offset|offset|absdimension|
onanimfinished|onanimfinished,scripttype||T
onanimstarted|onanimstarted,scripttype||T
onarrowpressed|onarrowpressed,scripttype||T
onattributechanged|onattributechanged,scripttype||T
onbuttonupdate|onbuttonupdate,scripttype||T
onchar|onchar,scripttype||T
oncharcomposition|oncharcomposition,scripttype||T
onclick|onclick,scripttype||T
oncolorselect|oncolorselect,scripttype||T
oncooldowndone|oncooldowndone,scripttype||T
oncursorchanged|oncursorchanged,scripttype||T
ondisable|ondisable,scripttype||T
ondoubleclick|ondoubleclick,scripttype||T
ondragstart|ondragstart,scripttype||T
ondragstop|ondragstop,scripttype||T
ondressmodel|ondressmodel,scripttype||T
oneditfocusgained|oneditfocusgained,scripttype||T
oneditfocuslost|oneditfocuslost,scripttype||T
onenable|onenable,scripttype||T
onenter|onenter,scripttype||T
onenterpressed|onenterpressed,scripttype||T
onerror|onerror,scripttype||T
onescapepressed|onescapepressed,scripttype||T
onevent|onevent,scripttype||T
onexternallink|onexternallink,scripttype||T
onfinished|onfinished,scripttype||T
ongamepadbuttondown|ongamepadbuttondown,scripttype||T
ongamepadbuttonup|ongamepadbuttonup,scripttype||T
ongamepadstick|ongamepadstick,scripttype||T
onhide|onhide,scripttype||T
onhorizontalscroll|onhorizontalscroll,scripttype||T
onhyperlinkclick|onhyperlinkclick,scripttype||T
onhyperlinkenter|onhyperlinkenter,scripttype||T
onhyperlinkleave|onhyperlinkleave,scripttype||T
oninputlanguagechanged|oninputlanguagechanged,scripttype||T
onkeydown|onkeydown,scripttype||T
onkeyup|onkeyup,scripttype||T
onleave|onleave,scripttype||T
onload|onload,scripttype||T
onloop|onloop,scripttype||T
onminmaxchanged|onminmaxchanged,scripttype||T
onmodelcleared|onmodelcleared,scripttype||T
onmodelloaded|onmodelloaded,scripttype||T
onmodelloading|onmodelloading,scripttype||T
onmousedown|onmousedown,scripttype||T
onmouseup|onmouseup,scripttype||T
onmousewheel|onmousewheel,scripttype||T
onmoviefinished|onmoviefinished,scripttype||T
onpanfinished|onpanfinished,scripttype||T
onpause|onpause,scripttype||T
onplay|onplay,scripttype||T
onreceivedrag|onreceivedrag,scripttype||T
onrequestnewsize|onrequestnewsize,scripttype||T
onscrollrangechanged|onscrollrangechanged,scripttype||T
onshow|onshow,scripttype||T
onsizechanged|onsizechanged,scripttype||T
onspacepressed|onspacepressed,scripttype||T
onstop|onstop,scripttype||T
ontabpressed|ontabpressed,scripttype||T
ontextchanged|ontextchanged,scripttype||T
ontextset|ontextset,scripttype||T
ontooltipcleared|ontooltipcleared,scripttype||T
ontooltipsetdefaultanchor|ontooltipsetdefaultanchor,scripttype||T
ontooltipsetframestack|ontooltipsetframestack,scripttype||T
onuimapchanged|onuimapchanged,scripttype||T
onupdate|onupdate,scripttype||T
onvaluechanged|onvaluechanged,scripttype||T
onverticalscroll|onverticalscroll,scripttype||T
origin|origin,dimension|absdimension,reldimension|
path|path,animation|controlpoints,keyvalues,scripts|N
playermodel|playermodel,frame,layoutframe|animations,attributes,forbiddenaspects,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,mixins,scripts,size|IN
postclick|postclick,scripttype||T
preclick|preclick,scripttype||T
pushedfont|pushedfont,buttonfont|color,shadow|N
pushedtextoffset|pushedtextoffset|absdimension|
pushedtexture|pushedtexture|animations,gradient,radialprogressbar,texcoords,anchors,color,keyvalues,mixins,scripts,size|N
questpoiframe|questpoiframe,poiframe,frame,layoutframe|animations,attributes,forbiddenaspects,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,mixins,scripts,size|IN
radialprogress|radialprogress,animation|keyvalues,scripts|N
radialprogressbar|radialprogressbar||
rect|rect||
reldimension|reldimension||
relinset|relinset||
resizebounds|resizebounds|maxresize,minresize|
rotation|rotation,animation|keyvalues,scripts|N
scale|scale,animation|origin,keyvalues,scripts|N
scenariopoiframe|scenariopoiframe,poiframe,frame,layoutframe|animations,attributes,forbiddenaspects,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,mixins,scripts,size|IN
scopedmodifier|scopedmodifier|actor,animationgroup,layoutframe,script|
script|script||T
scripts|scripts|scripttype|
scrollchild|scrollchild|frame|
scrollframe|scrollframe,frame,layoutframe|scrollchild,animations,attributes,forbiddenaspects,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,mixins,scripts,size|IN
shadow|shadow|color,offset|
simplehtml|simplehtml,frame,layoutframe|fontstring,fontstringheader1,fontstringheader2,fontstringheader3,animations,attributes,forbiddenaspects,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,mixins,scripts,size|IN
size|size|absdimension|
slider|slider,frame,layoutframe|thumbtexture,animations,attributes,forbiddenaspects,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,mixins,scripts,size|IN
statusbar|statusbar,frame,layoutframe|barcolor,bartexture,animations,attributes,forbiddenaspects,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,mixins,scripts,size|IN
swipetexture|swipetexture|animations,gradient,radialprogressbar,texcoords,anchors,color,keyvalues,mixins,scripts,size|N
tabardmodel|tabardmodel,frame,layoutframe|animations,attributes,forbiddenaspects,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,mixins,scripts,size|IN
texcoords|texcoords|rect|
textinsets|textinsets,insets|absinset,relinset|
texture|texture,layoutframe|animations,gradient,radialprogressbar,texcoords,anchors,color,keyvalues,mixins,scripts,size|N
texturecoordtranslation|texturecoordtranslation,animation|keyvalues,scripts|N
thumbtexture|thumbtexture|animations,gradient,radialprogressbar,texcoords,anchors,color,keyvalues,mixins,scripts,size|N
translation|translation,animation|keyvalues,scripts|N
ui|ui|actor,animation,animationgroup,font,fontfamily,include,layoutframe,scopedmodifier,script|RC
unitpositionframe|unitpositionframe,frame,layoutframe|animations,attributes,forbiddenaspects,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,mixins,scripts,size|IN
viewinsets|viewinsets||
worldframe|worldframe,frame,layoutframe|animations,attributes,forbiddenaspects,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,mixins,scripts,size|IN"#;

const MAINLINE_PTR_DATA: &str = r#"absdimension|absdimension||
absinset|absinset||
absvalue|absvalue||
accessrestriction|accessrestriction||
accessrestrictions|accessrestrictions|accessrestriction|
actor|actor|scripts|N
alpha|alpha,animation|keyvalues,scripts|N
anchor|anchor|offset|
anchors|anchors|anchor|
animation|animation|keyvalues,scripts|N
animationgroup|animationgroup|animation,keyvalues,scripts|NL
animations|animations|animationgroup|
archaeologydigsiteframe|archaeologydigsiteframe,frame,layoutframe|accessrestrictions,animations,attributes,forbiddenaspects,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,mixins,scripts,size|IN
attribute|attribute||N
attributes|attributes|attribute|
barcolor|barcolor,color||
bartexture|bartexture|animations,gradient,radialprogressbar,texcoords,anchors,color,keyvalues,mixins,scripts,size|N
binding|binding||TN
bindings|bindings|binding,modifiedclick|R
blingtexture|blingtexture|animations,gradient,radialprogressbar,texcoords,anchors,color,keyvalues,mixins,scripts,size|N
browser|browser,frame,layoutframe|accessrestrictions,animations,attributes,forbiddenaspects,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,mixins,scripts,size|IN
button|button,frame,layoutframe|buttonfont,buttontext,disabledtexture,highlighttexture,normaltexture,pushedtextoffset,pushedtexture,accessrestrictions,animations,attributes,forbiddenaspects,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,mixins,scripts,size|IN
buttontext|buttontext|fontheight,shadow,anchors,color,keyvalues,mixins,scripts,size|N
checkbutton|checkbutton,button,frame,layoutframe|checkedtexture,disabledcheckedtexture,buttonfont,buttontext,disabledtexture,highlighttexture,normaltexture,pushedtextoffset,pushedtexture,accessrestrictions,animations,attributes,forbiddenaspects,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,mixins,scripts,size|IN
checkedtexture|checkedtexture|animations,gradient,radialprogressbar,texcoords,anchors,color,keyvalues,mixins,scripts,size|N
checkout|checkout,frame,layoutframe|accessrestrictions,animations,attributes,forbiddenaspects,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,mixins,scripts,size|IN
cinematicmodel|cinematicmodel,frame,layoutframe|accessrestrictions,animations,attributes,forbiddenaspects,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,mixins,scripts,size|IN
color|color||
coloralphatexture|coloralphatexture|animations,gradient,radialprogressbar,texcoords,anchors,color,keyvalues,mixins,scripts,size|N
coloralphathumbtexture|coloralphathumbtexture|animations,gradient,radialprogressbar,texcoords,anchors,color,keyvalues,mixins,scripts,size|N
colorselect|colorselect,frame,layoutframe|coloralphatexture,coloralphathumbtexture,colorvaluetexture,colorvaluethumbtexture,colorwheeltexture,colorwheelthumbtexture,accessrestrictions,animations,attributes,forbiddenaspects,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,mixins,scripts,size|IN
colorvaluetexture|colorvaluetexture|animations,gradient,radialprogressbar,texcoords,anchors,color,keyvalues,mixins,scripts,size|N
colorvaluethumbtexture|colorvaluethumbtexture|animations,gradient,radialprogressbar,texcoords,anchors,color,keyvalues,mixins,scripts,size|N
colorwheeltexture|colorwheeltexture|animations,gradient,radialprogressbar,texcoords,anchors,color,keyvalues,mixins,scripts,size|N
colorwheelthumbtexture|colorwheelthumbtexture|animations,gradient,radialprogressbar,texcoords,anchors,color,keyvalues,mixins,scripts,size|N
controlpoint|controlpoint||
controlpoints|controlpoints|controlpoint|
cooldown|cooldown,frame,layoutframe|blingtexture,edgetexture,swipetexture,accessrestrictions,animations,attributes,forbiddenaspects,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,mixins,scripts,size|IN
disabledcheckedtexture|disabledcheckedtexture|animations,gradient,radialprogressbar,texcoords,anchors,color,keyvalues,mixins,scripts,size|N
disabledfont|disabledfont,buttonfont|color,shadow|N
disabledtexture|disabledtexture|animations,gradient,radialprogressbar,texcoords,anchors,color,keyvalues,mixins,scripts,size|N
dressupmodel|dressupmodel,frame,layoutframe|accessrestrictions,animations,attributes,forbiddenaspects,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,mixins,scripts,size|IN
edgetexture|edgetexture|animations,gradient,radialprogressbar,texcoords,anchors,color,keyvalues,mixins,scripts,size|N
editbox|editbox,frame,layoutframe|fontstring,highlightcolor,textinsets,accessrestrictions,animations,attributes,forbiddenaspects,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,mixins,scripts,size|IN
flipbook|flipbook,animation|keyvalues,scripts|N
fogofwarframe|fogofwarframe,frame,layoutframe|accessrestrictions,animations,attributes,forbiddenaspects,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,mixins,scripts,size|IN
font|font|color,shadow|N
fontfamily|fontfamily|member|N
fontheight|fontheight,value|absvalue|
fontstring|fontstring,layoutframe|fontheight,shadow,anchors,color,keyvalues,mixins,scripts,size|N
fontstringheader1|fontstringheader1|fontheight,shadow,anchors,color,keyvalues,mixins,scripts,size|N
fontstringheader2|fontstringheader2|fontheight,shadow,anchors,color,keyvalues,mixins,scripts,size|N
fontstringheader3|fontstringheader3|fontheight,shadow,anchors,color,keyvalues,mixins,scripts,size|N
forbiddenaspect|forbiddenaspect||
forbiddenaspects|forbiddenaspects|forbiddenaspect|
frame|frame,layoutframe|accessrestrictions,animations,attributes,forbiddenaspects,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,mixins,scripts,size|IN
frames|frames|frame|
gametooltip|gametooltip,frame,layoutframe|accessrestrictions,animations,attributes,forbiddenaspects,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,mixins,scripts,size|IN
gradient|gradient|maxcolor,mincolor|
highlightcolor|highlightcolor,color||
highlightfont|highlightfont,buttonfont|color,shadow|N
highlighttexture|highlighttexture|animations,gradient,radialprogressbar,texcoords,anchors,color,keyvalues,mixins,scripts,size|N
hitrectinsets|hitrectinsets,insets|absinset,relinset|
include|include||
keyvalue|keyvalue||
keyvalues|keyvalues|keyvalue|
layer|layer|fontstring,line,texture|
layers|layers|layer|
line|line,layoutframe|anchors,color,keyvalues,mixins,scripts,size|N
linescale|linescale,animation|origin,keyvalues,scripts|N
maskedtexture|maskedtexture||
maskedtextures|maskedtextures|maskedtexture|
masktexture|masktexture,texture,layoutframe|maskedtextures,animations,gradient,radialprogressbar,texcoords,anchors,color,keyvalues,mixins,scripts,size|N
maxcolor|maxcolor,color||
maxresize|maxresize,dimension|absdimension,reldimension|
member|member|font|
messageframe|messageframe,frame,layoutframe|fontstring,accessrestrictions,animations,attributes,forbiddenaspects,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,mixins,scripts,size|IN
mincolor|mincolor,color||
minimap|minimap,frame,layoutframe|accessrestrictions,animations,attributes,forbiddenaspects,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,mixins,scripts,size|IN
minresize|minresize,dimension|absdimension,reldimension|
mixin|mixin||
mixins|mixins|mixin|
model|model,frame,layoutframe|accessrestrictions,animations,attributes,forbiddenaspects,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,mixins,scripts,size|IN
modelscene|modelscene,frame,layoutframe|viewinsets,accessrestrictions,animations,attributes,forbiddenaspects,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,mixins,scripts,size|IN
modifiedclick|modifiedclick||
movieframe|movieframe,frame,layoutframe|accessrestrictions,animations,attributes,forbiddenaspects,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,mixins,scripts,size|IN
normalfont|normalfont,buttonfont|color,shadow|N
normaltexture|normaltexture|animations,gradient,radialprogressbar,texcoords,anchors,color,keyvalues,mixins,scripts,size|N
offscreenframe|offscreenframe,frame,layoutframe|accessrestrictions,animations,attributes,forbiddenaspects,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,mixins,scripts,size|IN
offset|offset|absdimension|
onanimfinished|onanimfinished,scripttype||T
onanimstarted|onanimstarted,scripttype||T
onarrowpressed|onarrowpressed,scripttype||T
onattributechanged|onattributechanged,scripttype||T
onbuttonupdate|onbuttonupdate,scripttype||T
onchar|onchar,scripttype||T
oncharcomposition|oncharcomposition,scripttype||T
onclick|onclick,scripttype||T
oncolorselect|oncolorselect,scripttype||T
oncooldowndone|oncooldowndone,scripttype||T
oncursorchanged|oncursorchanged,scripttype||T
ondisable|ondisable,scripttype||T
ondoubleclick|ondoubleclick,scripttype||T
ondragstart|ondragstart,scripttype||T
ondragstop|ondragstop,scripttype||T
ondressmodel|ondressmodel,scripttype||T
oneditfocusgained|oneditfocusgained,scripttype||T
oneditfocuslost|oneditfocuslost,scripttype||T
onenable|onenable,scripttype||T
onenter|onenter,scripttype||T
onenterpressed|onenterpressed,scripttype||T
onerror|onerror,scripttype||T
onescapepressed|onescapepressed,scripttype||T
onevent|onevent,scripttype||T
onexternallink|onexternallink,scripttype||T
onfinished|onfinished,scripttype||T
ongamepadbuttondown|ongamepadbuttondown,scripttype||T
ongamepadbuttonup|ongamepadbuttonup,scripttype||T
ongamepadstick|ongamepadstick,scripttype||T
onhide|onhide,scripttype||T
onhorizontalscroll|onhorizontalscroll,scripttype||T
onhyperlinkclick|onhyperlinkclick,scripttype||T
onhyperlinkenter|onhyperlinkenter,scripttype||T
onhyperlinkleave|onhyperlinkleave,scripttype||T
oninputlanguagechanged|oninputlanguagechanged,scripttype||T
onkeydown|onkeydown,scripttype||T
onkeyup|onkeyup,scripttype||T
onleave|onleave,scripttype||T
onload|onload,scripttype||T
onloop|onloop,scripttype||T
onminmaxchanged|onminmaxchanged,scripttype||T
onmodelcleared|onmodelcleared,scripttype||T
onmodelloaded|onmodelloaded,scripttype||T
onmodelloading|onmodelloading,scripttype||T
onmousedown|onmousedown,scripttype||T
onmouseup|onmouseup,scripttype||T
onmousewheel|onmousewheel,scripttype||T
onmoviefinished|onmoviefinished,scripttype||T
onpanfinished|onpanfinished,scripttype||T
onpause|onpause,scripttype||T
onplay|onplay,scripttype||T
onreceivedrag|onreceivedrag,scripttype||T
onrequestnewsize|onrequestnewsize,scripttype||T
onscrollrangechanged|onscrollrangechanged,scripttype||T
onshow|onshow,scripttype||T
onsignal|onsignal,scripttype||T
onsizechanged|onsizechanged,scripttype||T
onspacepressed|onspacepressed,scripttype||T
onstop|onstop,scripttype||T
ontabpressed|ontabpressed,scripttype||T
ontextchanged|ontextchanged,scripttype||T
ontextset|ontextset,scripttype||T
ontooltipcleared|ontooltipcleared,scripttype||T
ontooltipsetdefaultanchor|ontooltipsetdefaultanchor,scripttype||T
ontooltipsetframestack|ontooltipsetframestack,scripttype||T
onuimapchanged|onuimapchanged,scripttype||T
onupdate|onupdate,scripttype||T
onvaluechanged|onvaluechanged,scripttype||T
onverticalscroll|onverticalscroll,scripttype||T
origin|origin,dimension|absdimension,reldimension|
path|path,animation|controlpoints,keyvalues,scripts|N
playermodel|playermodel,frame,layoutframe|accessrestrictions,animations,attributes,forbiddenaspects,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,mixins,scripts,size|IN
postclick|postclick,scripttype||T
preclick|preclick,scripttype||T
pushedfont|pushedfont,buttonfont|color,shadow|N
pushedtextoffset|pushedtextoffset|absdimension|
pushedtexture|pushedtexture|animations,gradient,radialprogressbar,texcoords,anchors,color,keyvalues,mixins,scripts,size|N
questpoiframe|questpoiframe,poiframe,frame,layoutframe|accessrestrictions,animations,attributes,forbiddenaspects,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,mixins,scripts,size|IN
radialprogress|radialprogress,animation|keyvalues,scripts|N
radialprogressbar|radialprogressbar||
rect|rect||
reldimension|reldimension||
relinset|relinset||
resizebounds|resizebounds|maxresize,minresize|
rotation|rotation,animation|keyvalues,scripts|N
scale|scale,animation|origin,keyvalues,scripts|N
scenariopoiframe|scenariopoiframe,poiframe,frame,layoutframe|accessrestrictions,animations,attributes,forbiddenaspects,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,mixins,scripts,size|IN
scopedmodifier|scopedmodifier|actor,animationgroup,layoutframe,script|
script|script||T
scripts|scripts|scripttype|
scrollchild|scrollchild|frame|
scrollframe|scrollframe,frame,layoutframe|scrollchild,accessrestrictions,animations,attributes,forbiddenaspects,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,mixins,scripts,size|IN
shadow|shadow|color,offset|
simplehtml|simplehtml,frame,layoutframe|fontstring,fontstringheader1,fontstringheader2,fontstringheader3,accessrestrictions,animations,attributes,forbiddenaspects,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,mixins,scripts,size|IN
size|size|absdimension|
slider|slider,frame,layoutframe|thumbtexture,accessrestrictions,animations,attributes,forbiddenaspects,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,mixins,scripts,size|IN
statusbar|statusbar,frame,layoutframe|barcolor,bartexture,accessrestrictions,animations,attributes,forbiddenaspects,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,mixins,scripts,size|IN
swipetexture|swipetexture|animations,gradient,radialprogressbar,texcoords,anchors,color,keyvalues,mixins,scripts,size|N
tabardmodel|tabardmodel,frame,layoutframe|accessrestrictions,animations,attributes,forbiddenaspects,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,mixins,scripts,size|IN
texcoords|texcoords|rect|
textinsets|textinsets,insets|absinset,relinset|
texture|texture,layoutframe|animations,gradient,radialprogressbar,texcoords,anchors,color,keyvalues,mixins,scripts,size|N
texturecoordtranslation|texturecoordtranslation,animation|keyvalues,scripts|N
thumbtexture|thumbtexture|animations,gradient,radialprogressbar,texcoords,anchors,color,keyvalues,mixins,scripts,size|N
translation|translation,animation|keyvalues,scripts|N
ui|ui|actor,animation,animationgroup,font,fontfamily,include,layoutframe,scopedmodifier,script|RC
unitpositionframe|unitpositionframe,frame,layoutframe|accessrestrictions,animations,attributes,forbiddenaspects,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,mixins,scripts,size|IN
viewinsets|viewinsets||
worldframe|worldframe,frame,layoutframe|accessrestrictions,animations,attributes,forbiddenaspects,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,mixins,scripts,size|IN"#;

const FOREVER_DATA: &str = r#"absdimension|absdimension||
absinset|absinset||
absvalue|absvalue||
actor|actor|scripts|N
alpha|alpha,animation|keyvalues,scripts|N
anchor|anchor|offset|
anchors|anchors|anchor|
animation|animation|keyvalues,scripts|N
animationgroup|animationgroup|animation,keyvalues,scripts|NL
animations|animations|animationgroup|
archaeologydigsiteframe|archaeologydigsiteframe,frame,layoutframe|animations,attributes,forbiddenaspects,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,mixins,scripts,size|IN
attribute|attribute||N
attributes|attributes|attribute|
barcolor|barcolor,color||
bartexture|bartexture|animations,gradient,radialprogressbar,texcoords,anchors,color,keyvalues,mixins,scripts,size|N
binding|binding||TN
bindings|bindings|binding,modifiedclick|R
blingtexture|blingtexture|animations,gradient,radialprogressbar,texcoords,anchors,color,keyvalues,mixins,scripts,size|N
browser|browser,frame,layoutframe|animations,attributes,forbiddenaspects,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,mixins,scripts,size|IN
button|button,frame,layoutframe|buttonfont,buttontext,disabledtexture,highlighttexture,normaltexture,pushedtextoffset,pushedtexture,animations,attributes,forbiddenaspects,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,mixins,scripts,size|IN
buttontext|buttontext|fontheight,shadow,anchors,color,keyvalues,mixins,scripts,size|N
checkbutton|checkbutton,button,frame,layoutframe|checkedtexture,disabledcheckedtexture,buttonfont,buttontext,disabledtexture,highlighttexture,normaltexture,pushedtextoffset,pushedtexture,animations,attributes,forbiddenaspects,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,mixins,scripts,size|IN
checkedtexture|checkedtexture|animations,gradient,radialprogressbar,texcoords,anchors,color,keyvalues,mixins,scripts,size|N
checkout|checkout,frame,layoutframe|animations,attributes,forbiddenaspects,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,mixins,scripts,size|IN
cinematicmodel|cinematicmodel,frame,layoutframe|animations,attributes,forbiddenaspects,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,mixins,scripts,size|IN
color|color||
coloralphatexture|coloralphatexture|animations,gradient,radialprogressbar,texcoords,anchors,color,keyvalues,mixins,scripts,size|N
coloralphathumbtexture|coloralphathumbtexture|animations,gradient,radialprogressbar,texcoords,anchors,color,keyvalues,mixins,scripts,size|N
colorselect|colorselect,frame,layoutframe|coloralphatexture,coloralphathumbtexture,colorvaluetexture,colorvaluethumbtexture,colorwheeltexture,colorwheelthumbtexture,animations,attributes,forbiddenaspects,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,mixins,scripts,size|IN
colorvaluetexture|colorvaluetexture|animations,gradient,radialprogressbar,texcoords,anchors,color,keyvalues,mixins,scripts,size|N
colorvaluethumbtexture|colorvaluethumbtexture|animations,gradient,radialprogressbar,texcoords,anchors,color,keyvalues,mixins,scripts,size|N
colorwheeltexture|colorwheeltexture|animations,gradient,radialprogressbar,texcoords,anchors,color,keyvalues,mixins,scripts,size|N
colorwheelthumbtexture|colorwheelthumbtexture|animations,gradient,radialprogressbar,texcoords,anchors,color,keyvalues,mixins,scripts,size|N
controlpoint|controlpoint||
controlpoints|controlpoints|controlpoint|
cooldown|cooldown,frame,layoutframe|blingtexture,edgetexture,swipetexture,animations,attributes,forbiddenaspects,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,mixins,scripts,size|IN
disabledcheckedtexture|disabledcheckedtexture|animations,gradient,radialprogressbar,texcoords,anchors,color,keyvalues,mixins,scripts,size|N
disabledfont|disabledfont,buttonfont|color,shadow|N
disabledtexture|disabledtexture|animations,gradient,radialprogressbar,texcoords,anchors,color,keyvalues,mixins,scripts,size|N
dressupmodel|dressupmodel,frame,layoutframe|animations,attributes,forbiddenaspects,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,mixins,scripts,size|IN
edgetexture|edgetexture|animations,gradient,radialprogressbar,texcoords,anchors,color,keyvalues,mixins,scripts,size|N
editbox|editbox,frame,layoutframe|fontstring,highlightcolor,textinsets,animations,attributes,forbiddenaspects,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,mixins,scripts,size|IN
flipbook|flipbook,animation|keyvalues,scripts|N
fogofwarframe|fogofwarframe,frame,layoutframe|animations,attributes,forbiddenaspects,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,mixins,scripts,size|IN
font|font|color,shadow|N
fontfamily|fontfamily|member|N
fontheight|fontheight,value|absvalue|
fontstring|fontstring,layoutframe|fontheight,shadow,anchors,color,keyvalues,mixins,scripts,size|N
fontstringheader1|fontstringheader1|fontheight,shadow,anchors,color,keyvalues,mixins,scripts,size|N
fontstringheader2|fontstringheader2|fontheight,shadow,anchors,color,keyvalues,mixins,scripts,size|N
fontstringheader3|fontstringheader3|fontheight,shadow,anchors,color,keyvalues,mixins,scripts,size|N
forbiddenaspect|forbiddenaspect||
forbiddenaspects|forbiddenaspects|forbiddenaspect|
frame|frame,layoutframe|animations,attributes,forbiddenaspects,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,mixins,scripts,size|IN
frames|frames|frame|
gametooltip|gametooltip,frame,layoutframe|animations,attributes,forbiddenaspects,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,mixins,scripts,size|IN
gradient|gradient|maxcolor,mincolor|
highlightcolor|highlightcolor,color||
highlightfont|highlightfont,buttonfont|color,shadow|N
highlighttexture|highlighttexture|animations,gradient,radialprogressbar,texcoords,anchors,color,keyvalues,mixins,scripts,size|N
hitrectinsets|hitrectinsets,insets|absinset,relinset|
include|include||
keyvalue|keyvalue||
keyvalues|keyvalues|keyvalue|
layer|layer|fontstring,line,texture|
layers|layers|layer|
line|line,layoutframe|anchors,color,keyvalues,mixins,scripts,size|N
linescale|linescale,animation|origin,keyvalues,scripts|N
maskedtexture|maskedtexture||
maskedtextures|maskedtextures|maskedtexture|
masktexture|masktexture,texture,layoutframe|maskedtextures,animations,gradient,radialprogressbar,texcoords,anchors,color,keyvalues,mixins,scripts,size|N
maxcolor|maxcolor,color||
maxresize|maxresize,dimension|absdimension,reldimension|
member|member|font|
messageframe|messageframe,frame,layoutframe|fontstring,animations,attributes,forbiddenaspects,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,mixins,scripts,size|IN
mincolor|mincolor,color||
minimap|minimap,frame,layoutframe|animations,attributes,forbiddenaspects,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,mixins,scripts,size|IN
minresize|minresize,dimension|absdimension,reldimension|
mixin|mixin||
mixins|mixins|mixin|
model|model,frame,layoutframe|animations,attributes,forbiddenaspects,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,mixins,scripts,size|IN
modelscene|modelscene,frame,layoutframe|viewinsets,animations,attributes,forbiddenaspects,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,mixins,scripts,size|IN
modifiedclick|modifiedclick||
movieframe|movieframe,frame,layoutframe|animations,attributes,forbiddenaspects,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,mixins,scripts,size|IN
normalfont|normalfont,buttonfont|color,shadow|N
normaltexture|normaltexture|animations,gradient,radialprogressbar,texcoords,anchors,color,keyvalues,mixins,scripts,size|N
offscreenframe|offscreenframe,frame,layoutframe|animations,attributes,forbiddenaspects,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,mixins,scripts,size|IN
offset|offset|absdimension|
onanimfinished|onanimfinished,scripttype||T
onanimstarted|onanimstarted,scripttype||T
onarrowpressed|onarrowpressed,scripttype||T
onattributechanged|onattributechanged,scripttype||T
onbuttonupdate|onbuttonupdate,scripttype||T
onchar|onchar,scripttype||T
oncharcomposition|oncharcomposition,scripttype||T
onclick|onclick,scripttype||T
oncolorselect|oncolorselect,scripttype||T
oncooldowndone|oncooldowndone,scripttype||T
oncursorchanged|oncursorchanged,scripttype||T
ondisable|ondisable,scripttype||T
ondoubleclick|ondoubleclick,scripttype||T
ondragstart|ondragstart,scripttype||T
ondragstop|ondragstop,scripttype||T
ondressmodel|ondressmodel,scripttype||T
oneditfocusgained|oneditfocusgained,scripttype||T
oneditfocuslost|oneditfocuslost,scripttype||T
onenable|onenable,scripttype||T
onenter|onenter,scripttype||T
onenterpressed|onenterpressed,scripttype||T
onerror|onerror,scripttype||T
onescapepressed|onescapepressed,scripttype||T
onevent|onevent,scripttype||T
onexternallink|onexternallink,scripttype||T
onfinished|onfinished,scripttype||T
ongamepadbuttondown|ongamepadbuttondown,scripttype||T
ongamepadbuttonup|ongamepadbuttonup,scripttype||T
ongamepadstick|ongamepadstick,scripttype||T
onhide|onhide,scripttype||T
onhorizontalscroll|onhorizontalscroll,scripttype||T
onhyperlinkclick|onhyperlinkclick,scripttype||T
onhyperlinkenter|onhyperlinkenter,scripttype||T
onhyperlinkleave|onhyperlinkleave,scripttype||T
oninputlanguagechanged|oninputlanguagechanged,scripttype||T
onkeydown|onkeydown,scripttype||T
onkeyup|onkeyup,scripttype||T
onleave|onleave,scripttype||T
onload|onload,scripttype||T
onloop|onloop,scripttype||T
onminmaxchanged|onminmaxchanged,scripttype||T
onmodelcleared|onmodelcleared,scripttype||T
onmodelloaded|onmodelloaded,scripttype||T
onmodelloading|onmodelloading,scripttype||T
onmousedown|onmousedown,scripttype||T
onmouseup|onmouseup,scripttype||T
onmousewheel|onmousewheel,scripttype||T
onmoviefinished|onmoviefinished,scripttype||T
onpanfinished|onpanfinished,scripttype||T
onpause|onpause,scripttype||T
onplay|onplay,scripttype||T
onreceivedrag|onreceivedrag,scripttype||T
onrequestnewsize|onrequestnewsize,scripttype||T
onscrollrangechanged|onscrollrangechanged,scripttype||T
onshow|onshow,scripttype||T
onsizechanged|onsizechanged,scripttype||T
onspacepressed|onspacepressed,scripttype||T
onstop|onstop,scripttype||T
ontabpressed|ontabpressed,scripttype||T
ontextchanged|ontextchanged,scripttype||T
ontextset|ontextset,scripttype||T
ontooltipcleared|ontooltipcleared,scripttype||T
ontooltipsetdefaultanchor|ontooltipsetdefaultanchor,scripttype||T
ontooltipsetframestack|ontooltipsetframestack,scripttype||T
onuimapchanged|onuimapchanged,scripttype||T
onupdate|onupdate,scripttype||T
onvaluechanged|onvaluechanged,scripttype||T
onverticalscroll|onverticalscroll,scripttype||T
origin|origin,dimension|absdimension,reldimension|
path|path,animation|controlpoints,keyvalues,scripts|N
playermodel|playermodel,frame,layoutframe|animations,attributes,forbiddenaspects,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,mixins,scripts,size|IN
postclick|postclick,scripttype||T
preclick|preclick,scripttype||T
pushedfont|pushedfont,buttonfont|color,shadow|N
pushedtextoffset|pushedtextoffset|absdimension|
pushedtexture|pushedtexture|animations,gradient,radialprogressbar,texcoords,anchors,color,keyvalues,mixins,scripts,size|N
questpoiframe|questpoiframe,poiframe,frame,layoutframe|animations,attributes,forbiddenaspects,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,mixins,scripts,size|IN
radialprogress|radialprogress,animation|keyvalues,scripts|N
radialprogressbar|radialprogressbar||
rect|rect||
reldimension|reldimension||
relinset|relinset||
resizebounds|resizebounds|maxresize,minresize|
rotation|rotation,animation|keyvalues,scripts|N
scale|scale,animation|origin,keyvalues,scripts|N
scenariopoiframe|scenariopoiframe,poiframe,frame,layoutframe|animations,attributes,forbiddenaspects,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,mixins,scripts,size|IN
scopedmodifier|scopedmodifier|actor,animationgroup,layoutframe,script|
script|script||T
scripts|scripts|scripttype|
scrollchild|scrollchild|frame|
scrollframe|scrollframe,frame,layoutframe|scrollchild,animations,attributes,forbiddenaspects,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,mixins,scripts,size|IN
shadow|shadow|color,offset|
simplehtml|simplehtml,frame,layoutframe|fontstring,fontstringheader1,fontstringheader2,fontstringheader3,animations,attributes,forbiddenaspects,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,mixins,scripts,size|IN
size|size|absdimension|
slider|slider,frame,layoutframe|thumbtexture,animations,attributes,forbiddenaspects,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,mixins,scripts,size|IN
statusbar|statusbar,frame,layoutframe|barcolor,bartexture,animations,attributes,forbiddenaspects,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,mixins,scripts,size|IN
swipetexture|swipetexture|animations,gradient,radialprogressbar,texcoords,anchors,color,keyvalues,mixins,scripts,size|N
tabardmodel|tabardmodel,frame,layoutframe|animations,attributes,forbiddenaspects,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,mixins,scripts,size|IN
texcoords|texcoords|rect|
textinsets|textinsets,insets|absinset,relinset|
texture|texture,layoutframe|animations,gradient,radialprogressbar,texcoords,anchors,color,keyvalues,mixins,scripts,size|N
texturecoordtranslation|texturecoordtranslation,animation|keyvalues,scripts|N
thumbtexture|thumbtexture|animations,gradient,radialprogressbar,texcoords,anchors,color,keyvalues,mixins,scripts,size|N
translation|translation,animation|keyvalues,scripts|N
ui|ui|actor,animation,animationgroup,font,fontfamily,include,layoutframe,scopedmodifier,script|RC
unitpositionframe|unitpositionframe,frame,layoutframe|animations,attributes,forbiddenaspects,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,mixins,scripts,size|IN
viewinsets|viewinsets||
worldframe|worldframe,frame,layoutframe|animations,attributes,forbiddenaspects,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,mixins,scripts,size|IN"#;

const CLASSIC_DATA: &str = r#"absdimension|absdimension||
absinset|absinset||
absvalue|absvalue||
actor|actor|scripts|N
alpha|alpha,animation|keyvalues,scripts|N
anchor|anchor|offset|
anchors|anchors|anchor|
animation|animation|keyvalues,scripts|N
animationgroup|animationgroup|animation,keyvalues,scripts|NL
animations|animations|animationgroup|
archaeologydigsiteframe|archaeologydigsiteframe,frame,layoutframe|animations,attributes,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,scripts,size|IN
attribute|attribute||N
attributes|attributes|attribute|
barcolor|barcolor,color||
bartexture|bartexture|animations,gradient,texcoords,anchors,color,keyvalues,scripts,size|N
binding|binding||TN
bindings|bindings|binding,modifiedclick|R
blingtexture|blingtexture|animations,gradient,texcoords,anchors,color,keyvalues,scripts,size|N
browser|browser,frame,layoutframe|animations,attributes,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,scripts,size|IN
button|button,frame,layoutframe|buttonfont,buttontext,disabledtexture,highlighttexture,normaltexture,pushedtextoffset,pushedtexture,animations,attributes,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,scripts,size|IN
buttontext|buttontext|fontheight,shadow,anchors,color,keyvalues,scripts,size|N
checkbutton|checkbutton,button,frame,layoutframe|checkedtexture,disabledcheckedtexture,buttonfont,buttontext,disabledtexture,highlighttexture,normaltexture,pushedtextoffset,pushedtexture,animations,attributes,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,scripts,size|IN
checkedtexture|checkedtexture|animations,gradient,texcoords,anchors,color,keyvalues,scripts,size|N
checkout|checkout,frame,layoutframe|animations,attributes,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,scripts,size|IN
cinematicmodel|cinematicmodel,frame,layoutframe|animations,attributes,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,scripts,size|IN
color|color||
coloralphatexture|coloralphatexture|animations,gradient,texcoords,anchors,color,keyvalues,scripts,size|N
coloralphathumbtexture|coloralphathumbtexture|animations,gradient,texcoords,anchors,color,keyvalues,scripts,size|N
colorselect|colorselect,frame,layoutframe|coloralphatexture,coloralphathumbtexture,colorvaluetexture,colorvaluethumbtexture,colorwheeltexture,colorwheelthumbtexture,animations,attributes,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,scripts,size|IN
colorvaluetexture|colorvaluetexture|animations,gradient,texcoords,anchors,color,keyvalues,scripts,size|N
colorvaluethumbtexture|colorvaluethumbtexture|animations,gradient,texcoords,anchors,color,keyvalues,scripts,size|N
colorwheeltexture|colorwheeltexture|animations,gradient,texcoords,anchors,color,keyvalues,scripts,size|N
colorwheelthumbtexture|colorwheelthumbtexture|animations,gradient,texcoords,anchors,color,keyvalues,scripts,size|N
controlpoint|controlpoint||
controlpoints|controlpoints|controlpoint|
cooldown|cooldown,frame,layoutframe|blingtexture,edgetexture,swipetexture,animations,attributes,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,scripts,size|IN
disabledcheckedtexture|disabledcheckedtexture|animations,gradient,texcoords,anchors,color,keyvalues,scripts,size|N
disabledfont|disabledfont,buttonfont|color,shadow|N
disabledtexture|disabledtexture|animations,gradient,texcoords,anchors,color,keyvalues,scripts,size|N
dressupmodel|dressupmodel,frame,layoutframe|animations,attributes,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,scripts,size|IN
edgetexture|edgetexture|animations,gradient,texcoords,anchors,color,keyvalues,scripts,size|N
editbox|editbox,frame,layoutframe|fontstring,highlightcolor,textinsets,animations,attributes,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,scripts,size|IN
flipbook|flipbook,animation|keyvalues,scripts|N
fogofwarframe|fogofwarframe,frame,layoutframe|animations,attributes,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,scripts,size|IN
font|font|color,shadow|N
fontfamily|fontfamily|member|N
fontheight|fontheight,value|absvalue|
fontstring|fontstring,layoutframe|fontheight,shadow,anchors,color,keyvalues,scripts,size|N
fontstringheader1|fontstringheader1|fontheight,shadow,anchors,color,keyvalues,scripts,size|N
fontstringheader2|fontstringheader2|fontheight,shadow,anchors,color,keyvalues,scripts,size|N
fontstringheader3|fontstringheader3|fontheight,shadow,anchors,color,keyvalues,scripts,size|N
frame|frame,layoutframe|animations,attributes,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,scripts,size|IN
frames|frames|frame|
gametooltip|gametooltip,frame,layoutframe|animations,attributes,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,scripts,size|IN
gradient|gradient|maxcolor,mincolor|
highlightcolor|highlightcolor,color||
highlightfont|highlightfont,buttonfont|color,shadow|N
highlighttexture|highlighttexture|animations,gradient,texcoords,anchors,color,keyvalues,scripts,size|N
hitrectinsets|hitrectinsets,insets|absinset,relinset|
include|include||
keyvalue|keyvalue||
keyvalues|keyvalues|keyvalue|
layer|layer|fontstring,line,texture|
layers|layers|layer|
line|line,layoutframe|anchors,color,keyvalues,scripts,size|N
linescale|linescale,animation|origin,keyvalues,scripts|N
maskedtexture|maskedtexture||
maskedtextures|maskedtextures|maskedtexture|
masktexture|masktexture,texture,layoutframe|maskedtextures,animations,gradient,texcoords,anchors,color,keyvalues,scripts,size|N
maxcolor|maxcolor,color||
maxresize|maxresize,dimension|absdimension,reldimension|
member|member|font|
messageframe|messageframe,frame,layoutframe|fontstring,animations,attributes,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,scripts,size|IN
mincolor|mincolor,color||
minimap|minimap,frame,layoutframe|animations,attributes,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,scripts,size|IN
minresize|minresize,dimension|absdimension,reldimension|
model|model,frame,layoutframe|animations,attributes,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,scripts,size|IN
modelscene|modelscene,frame,layoutframe|viewinsets,animations,attributes,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,scripts,size|IN
modifiedclick|modifiedclick||
movieframe|movieframe,frame,layoutframe|animations,attributes,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,scripts,size|IN
normalfont|normalfont,buttonfont|color,shadow|N
normaltexture|normaltexture|animations,gradient,texcoords,anchors,color,keyvalues,scripts,size|N
offscreenframe|offscreenframe,frame,layoutframe|animations,attributes,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,scripts,size|IN
offset|offset|absdimension|
onanimfinished|onanimfinished,scripttype||T
onanimstarted|onanimstarted,scripttype||T
onarrowpressed|onarrowpressed,scripttype||T
onattributechanged|onattributechanged,scripttype||T
onbuttonupdate|onbuttonupdate,scripttype||T
onchar|onchar,scripttype||T
oncharcomposition|oncharcomposition,scripttype||T
onclick|onclick,scripttype||T
oncolorselect|oncolorselect,scripttype||T
oncooldowndone|oncooldowndone,scripttype||T
oncursorchanged|oncursorchanged,scripttype||T
ondisable|ondisable,scripttype||T
ondoubleclick|ondoubleclick,scripttype||T
ondragstart|ondragstart,scripttype||T
ondragstop|ondragstop,scripttype||T
ondressmodel|ondressmodel,scripttype||T
oneditfocusgained|oneditfocusgained,scripttype||T
oneditfocuslost|oneditfocuslost,scripttype||T
onenable|onenable,scripttype||T
onenter|onenter,scripttype||T
onenterpressed|onenterpressed,scripttype||T
onerror|onerror,scripttype||T
onescapepressed|onescapepressed,scripttype||T
onevent|onevent,scripttype||T
onexternallink|onexternallink,scripttype||T
onfinished|onfinished,scripttype||T
ongamepadbuttondown|ongamepadbuttondown,scripttype||T
ongamepadbuttonup|ongamepadbuttonup,scripttype||T
ongamepadstick|ongamepadstick,scripttype||T
onhide|onhide,scripttype||T
onhorizontalscroll|onhorizontalscroll,scripttype||T
onhyperlinkclick|onhyperlinkclick,scripttype||T
onhyperlinkenter|onhyperlinkenter,scripttype||T
onhyperlinkleave|onhyperlinkleave,scripttype||T
oninputlanguagechanged|oninputlanguagechanged,scripttype||T
onkeydown|onkeydown,scripttype||T
onkeyup|onkeyup,scripttype||T
onleave|onleave,scripttype||T
onload|onload,scripttype||T
onloop|onloop,scripttype||T
onminmaxchanged|onminmaxchanged,scripttype||T
onmodelcleared|onmodelcleared,scripttype||T
onmodelloaded|onmodelloaded,scripttype||T
onmodelloading|onmodelloading,scripttype||T
onmousedown|onmousedown,scripttype||T
onmouseup|onmouseup,scripttype||T
onmousewheel|onmousewheel,scripttype||T
onmoviefinished|onmoviefinished,scripttype||T
onpanfinished|onpanfinished,scripttype||T
onpause|onpause,scripttype||T
onplay|onplay,scripttype||T
onreceivedrag|onreceivedrag,scripttype||T
onrequestnewsize|onrequestnewsize,scripttype||T
onscrollrangechanged|onscrollrangechanged,scripttype||T
onshow|onshow,scripttype||T
onsizechanged|onsizechanged,scripttype||T
onspacepressed|onspacepressed,scripttype||T
onstop|onstop,scripttype||T
ontabpressed|ontabpressed,scripttype||T
ontextchanged|ontextchanged,scripttype||T
ontextset|ontextset,scripttype||T
ontooltipaddmoney|ontooltipaddmoney,scripttype||T
ontooltipcleared|ontooltipcleared,scripttype||T
ontooltipsetachievement|ontooltipsetachievement,scripttype||T
ontooltipsetdefaultanchor|ontooltipsetdefaultanchor,scripttype||T
ontooltipsetequipmentset|ontooltipsetequipmentset,scripttype||T
ontooltipsetframestack|ontooltipsetframestack,scripttype||T
ontooltipsetitem|ontooltipsetitem,scripttype||T
ontooltipsetquest|ontooltipsetquest,scripttype||T
ontooltipsetspell|ontooltipsetspell,scripttype||T
ontooltipsetunit|ontooltipsetunit,scripttype||T
onuimapchanged|onuimapchanged,scripttype||T
onupdate|onupdate,scripttype||T
onvaluechanged|onvaluechanged,scripttype||T
onverticalscroll|onverticalscroll,scripttype||T
origin|origin,dimension|absdimension,reldimension|
path|path,animation|controlpoints,keyvalues,scripts|N
playermodel|playermodel,frame,layoutframe|animations,attributes,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,scripts,size|IN
postclick|postclick,scripttype||T
preclick|preclick,scripttype||T
pushedfont|pushedfont,buttonfont|color,shadow|N
pushedtextoffset|pushedtextoffset|absdimension|
pushedtexture|pushedtexture|animations,gradient,texcoords,anchors,color,keyvalues,scripts,size|N
questpoiframe|questpoiframe,poiframe,frame,layoutframe|animations,attributes,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,scripts,size|IN
rect|rect||
reldimension|reldimension||
relinset|relinset||
resizebounds|resizebounds|maxresize,minresize|
rotation|rotation,animation|keyvalues,scripts|N
scale|scale,animation|origin,keyvalues,scripts|N
scenariopoiframe|scenariopoiframe,poiframe,frame,layoutframe|animations,attributes,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,scripts,size|IN
scopedmodifier|scopedmodifier|actor,animationgroup,layoutframe,script|
script|script||T
scripts|scripts|scripttype|
scrollchild|scrollchild|frame|
scrollframe|scrollframe,frame,layoutframe|scrollchild,animations,attributes,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,scripts,size|IN
shadow|shadow|color,offset|
simplehtml|simplehtml,frame,layoutframe|fontstring,fontstringheader1,fontstringheader2,fontstringheader3,animations,attributes,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,scripts,size|IN
size|size|absdimension|
slider|slider,frame,layoutframe|thumbtexture,animations,attributes,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,scripts,size|IN
statusbar|statusbar,frame,layoutframe|barcolor,bartexture,animations,attributes,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,scripts,size|IN
swipetexture|swipetexture|animations,gradient,texcoords,anchors,color,keyvalues,scripts,size|N
tabardmodel|tabardmodel,frame,layoutframe|animations,attributes,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,scripts,size|IN
texcoords|texcoords|rect|
textinsets|textinsets,insets|absinset,relinset|
texture|texture,layoutframe|animations,gradient,texcoords,anchors,color,keyvalues,scripts,size|N
texturecoordtranslation|texturecoordtranslation,animation|keyvalues,scripts|N
thumbtexture|thumbtexture|animations,gradient,texcoords,anchors,color,keyvalues,scripts,size|N
translation|translation,animation|keyvalues,scripts|N
ui|ui|actor,animation,animationgroup,font,fontfamily,include,layoutframe,scopedmodifier,script|RC
unitpositionframe|unitpositionframe,frame,layoutframe|animations,attributes,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,scripts,size|IN
viewinsets|viewinsets||
worldframe|worldframe,frame,layoutframe|animations,attributes,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,scripts,size|IN"#;

const CLASSIC_ERA_DATA: &str = r#"absdimension|absdimension||
absinset|absinset||
absvalue|absvalue||
actor|actor|scripts|N
alpha|alpha,animation|keyvalues,scripts|N
anchor|anchor|offset|
anchors|anchors|anchor|
animation|animation|keyvalues,scripts|N
animationgroup|animationgroup|animation,keyvalues,scripts|NL
animations|animations|animationgroup|
archaeologydigsiteframe|archaeologydigsiteframe,frame,layoutframe|animations,attributes,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,scripts,size|IN
attribute|attribute||N
attributes|attributes|attribute|
barcolor|barcolor,color||
bartexture|bartexture|animations,gradient,texcoords,anchors,color,keyvalues,scripts,size|N
binding|binding||TN
bindings|bindings|binding,modifiedclick|R
blingtexture|blingtexture|animations,gradient,texcoords,anchors,color,keyvalues,scripts,size|N
browser|browser,frame,layoutframe|animations,attributes,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,scripts,size|IN
button|button,frame,layoutframe|buttonfont,buttontext,disabledtexture,highlighttexture,normaltexture,pushedtextoffset,pushedtexture,animations,attributes,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,scripts,size|IN
buttontext|buttontext|fontheight,shadow,anchors,color,keyvalues,scripts,size|N
checkbutton|checkbutton,button,frame,layoutframe|checkedtexture,disabledcheckedtexture,buttonfont,buttontext,disabledtexture,highlighttexture,normaltexture,pushedtextoffset,pushedtexture,animations,attributes,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,scripts,size|IN
checkedtexture|checkedtexture|animations,gradient,texcoords,anchors,color,keyvalues,scripts,size|N
checkout|checkout,frame,layoutframe|animations,attributes,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,scripts,size|IN
cinematicmodel|cinematicmodel,frame,layoutframe|animations,attributes,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,scripts,size|IN
color|color||
coloralphatexture|coloralphatexture|animations,gradient,texcoords,anchors,color,keyvalues,scripts,size|N
coloralphathumbtexture|coloralphathumbtexture|animations,gradient,texcoords,anchors,color,keyvalues,scripts,size|N
colorselect|colorselect,frame,layoutframe|coloralphatexture,coloralphathumbtexture,colorvaluetexture,colorvaluethumbtexture,colorwheeltexture,colorwheelthumbtexture,animations,attributes,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,scripts,size|IN
colorvaluetexture|colorvaluetexture|animations,gradient,texcoords,anchors,color,keyvalues,scripts,size|N
colorvaluethumbtexture|colorvaluethumbtexture|animations,gradient,texcoords,anchors,color,keyvalues,scripts,size|N
colorwheeltexture|colorwheeltexture|animations,gradient,texcoords,anchors,color,keyvalues,scripts,size|N
colorwheelthumbtexture|colorwheelthumbtexture|animations,gradient,texcoords,anchors,color,keyvalues,scripts,size|N
controlpoint|controlpoint||
controlpoints|controlpoints|controlpoint|
cooldown|cooldown,frame,layoutframe|blingtexture,edgetexture,swipetexture,animations,attributes,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,scripts,size|IN
disabledcheckedtexture|disabledcheckedtexture|animations,gradient,texcoords,anchors,color,keyvalues,scripts,size|N
disabledfont|disabledfont,buttonfont|color,shadow|N
disabledtexture|disabledtexture|animations,gradient,texcoords,anchors,color,keyvalues,scripts,size|N
dressupmodel|dressupmodel,frame,layoutframe|animations,attributes,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,scripts,size|IN
edgetexture|edgetexture|animations,gradient,texcoords,anchors,color,keyvalues,scripts,size|N
editbox|editbox,frame,layoutframe|fontstring,highlightcolor,textinsets,animations,attributes,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,scripts,size|IN
flipbook|flipbook,animation|keyvalues,scripts|N
fogofwarframe|fogofwarframe,frame,layoutframe|animations,attributes,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,scripts,size|IN
font|font|color,shadow|N
fontfamily|fontfamily|member|N
fontheight|fontheight,value|absvalue|
fontstring|fontstring,layoutframe|fontheight,shadow,anchors,color,keyvalues,scripts,size|N
fontstringheader1|fontstringheader1|fontheight,shadow,anchors,color,keyvalues,scripts,size|N
fontstringheader2|fontstringheader2|fontheight,shadow,anchors,color,keyvalues,scripts,size|N
fontstringheader3|fontstringheader3|fontheight,shadow,anchors,color,keyvalues,scripts,size|N
frame|frame,layoutframe|animations,attributes,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,scripts,size|IN
frames|frames|frame|
gametooltip|gametooltip,frame,layoutframe|animations,attributes,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,scripts,size|IN
gradient|gradient|maxcolor,mincolor|
highlightcolor|highlightcolor,color||
highlightfont|highlightfont,buttonfont|color,shadow|N
highlighttexture|highlighttexture|animations,gradient,texcoords,anchors,color,keyvalues,scripts,size|N
hitrectinsets|hitrectinsets,insets|absinset,relinset|
include|include||
keyvalue|keyvalue||
keyvalues|keyvalues|keyvalue|
layer|layer|fontstring,line,texture|
layers|layers|layer|
line|line,layoutframe|anchors,color,keyvalues,scripts,size|N
linescale|linescale,animation|origin,keyvalues,scripts|N
maskedtexture|maskedtexture||
maskedtextures|maskedtextures|maskedtexture|
masktexture|masktexture,texture,layoutframe|maskedtextures,animations,gradient,texcoords,anchors,color,keyvalues,scripts,size|N
maxcolor|maxcolor,color||
maxresize|maxresize,dimension|absdimension,reldimension|
member|member|font|
messageframe|messageframe,frame,layoutframe|fontstring,animations,attributes,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,scripts,size|IN
mincolor|mincolor,color||
minimap|minimap,frame,layoutframe|animations,attributes,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,scripts,size|IN
minresize|minresize,dimension|absdimension,reldimension|
model|model,frame,layoutframe|animations,attributes,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,scripts,size|IN
modelscene|modelscene,frame,layoutframe|viewinsets,animations,attributes,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,scripts,size|IN
modifiedclick|modifiedclick||
movieframe|movieframe,frame,layoutframe|animations,attributes,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,scripts,size|IN
normalfont|normalfont,buttonfont|color,shadow|N
normaltexture|normaltexture|animations,gradient,texcoords,anchors,color,keyvalues,scripts,size|N
offscreenframe|offscreenframe,frame,layoutframe|animations,attributes,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,scripts,size|IN
offset|offset|absdimension|
onanimfinished|onanimfinished,scripttype||T
onanimstarted|onanimstarted,scripttype||T
onarrowpressed|onarrowpressed,scripttype||T
onattributechanged|onattributechanged,scripttype||T
onbuttonupdate|onbuttonupdate,scripttype||T
onchar|onchar,scripttype||T
oncharcomposition|oncharcomposition,scripttype||T
onclick|onclick,scripttype||T
oncolorselect|oncolorselect,scripttype||T
oncooldowndone|oncooldowndone,scripttype||T
oncursorchanged|oncursorchanged,scripttype||T
ondisable|ondisable,scripttype||T
ondoubleclick|ondoubleclick,scripttype||T
ondragstart|ondragstart,scripttype||T
ondragstop|ondragstop,scripttype||T
ondressmodel|ondressmodel,scripttype||T
oneditfocusgained|oneditfocusgained,scripttype||T
oneditfocuslost|oneditfocuslost,scripttype||T
onenable|onenable,scripttype||T
onenter|onenter,scripttype||T
onenterpressed|onenterpressed,scripttype||T
onerror|onerror,scripttype||T
onescapepressed|onescapepressed,scripttype||T
onevent|onevent,scripttype||T
onexternallink|onexternallink,scripttype||T
onfinished|onfinished,scripttype||T
ongamepadbuttondown|ongamepadbuttondown,scripttype||T
ongamepadbuttonup|ongamepadbuttonup,scripttype||T
ongamepadstick|ongamepadstick,scripttype||T
onhide|onhide,scripttype||T
onhorizontalscroll|onhorizontalscroll,scripttype||T
onhyperlinkclick|onhyperlinkclick,scripttype||T
onhyperlinkenter|onhyperlinkenter,scripttype||T
onhyperlinkleave|onhyperlinkleave,scripttype||T
oninputlanguagechanged|oninputlanguagechanged,scripttype||T
onkeydown|onkeydown,scripttype||T
onkeyup|onkeyup,scripttype||T
onleave|onleave,scripttype||T
onload|onload,scripttype||T
onloop|onloop,scripttype||T
onminmaxchanged|onminmaxchanged,scripttype||T
onmodelcleared|onmodelcleared,scripttype||T
onmodelloaded|onmodelloaded,scripttype||T
onmodelloading|onmodelloading,scripttype||T
onmousedown|onmousedown,scripttype||T
onmouseup|onmouseup,scripttype||T
onmousewheel|onmousewheel,scripttype||T
onmoviefinished|onmoviefinished,scripttype||T
onpanfinished|onpanfinished,scripttype||T
onpause|onpause,scripttype||T
onplay|onplay,scripttype||T
onreceivedrag|onreceivedrag,scripttype||T
onrequestnewsize|onrequestnewsize,scripttype||T
onscrollrangechanged|onscrollrangechanged,scripttype||T
onshow|onshow,scripttype||T
onsizechanged|onsizechanged,scripttype||T
onspacepressed|onspacepressed,scripttype||T
onstop|onstop,scripttype||T
ontabpressed|ontabpressed,scripttype||T
ontextchanged|ontextchanged,scripttype||T
ontextset|ontextset,scripttype||T
ontooltipaddmoney|ontooltipaddmoney,scripttype||T
ontooltipcleared|ontooltipcleared,scripttype||T
ontooltipsetachievement|ontooltipsetachievement,scripttype||T
ontooltipsetdefaultanchor|ontooltipsetdefaultanchor,scripttype||T
ontooltipsetequipmentset|ontooltipsetequipmentset,scripttype||T
ontooltipsetframestack|ontooltipsetframestack,scripttype||T
ontooltipsetitem|ontooltipsetitem,scripttype||T
ontooltipsetquest|ontooltipsetquest,scripttype||T
ontooltipsetspell|ontooltipsetspell,scripttype||T
ontooltipsetunit|ontooltipsetunit,scripttype||T
onuimapchanged|onuimapchanged,scripttype||T
onupdate|onupdate,scripttype||T
onvaluechanged|onvaluechanged,scripttype||T
onverticalscroll|onverticalscroll,scripttype||T
origin|origin,dimension|absdimension,reldimension|
path|path,animation|controlpoints,keyvalues,scripts|N
playermodel|playermodel,frame,layoutframe|animations,attributes,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,scripts,size|IN
postclick|postclick,scripttype||T
preclick|preclick,scripttype||T
pushedfont|pushedfont,buttonfont|color,shadow|N
pushedtextoffset|pushedtextoffset|absdimension|
pushedtexture|pushedtexture|animations,gradient,texcoords,anchors,color,keyvalues,scripts,size|N
questpoiframe|questpoiframe,poiframe,frame,layoutframe|animations,attributes,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,scripts,size|IN
rect|rect||
reldimension|reldimension||
relinset|relinset||
resizebounds|resizebounds|maxresize,minresize|
rotation|rotation,animation|keyvalues,scripts|N
scale|scale,animation|origin,keyvalues,scripts|N
scenariopoiframe|scenariopoiframe,poiframe,frame,layoutframe|animations,attributes,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,scripts,size|IN
scopedmodifier|scopedmodifier|actor,animationgroup,layoutframe,script|
script|script||T
scripts|scripts|scripttype|
scrollchild|scrollchild|frame|
scrollframe|scrollframe,frame,layoutframe|scrollchild,animations,attributes,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,scripts,size|IN
shadow|shadow|color,offset|
simplehtml|simplehtml,frame,layoutframe|fontstring,fontstringheader1,fontstringheader2,fontstringheader3,animations,attributes,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,scripts,size|IN
size|size|absdimension|
slider|slider,frame,layoutframe|thumbtexture,animations,attributes,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,scripts,size|IN
statusbar|statusbar,frame,layoutframe|barcolor,bartexture,animations,attributes,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,scripts,size|IN
swipetexture|swipetexture|animations,gradient,texcoords,anchors,color,keyvalues,scripts,size|N
tabardmodel|tabardmodel,frame,layoutframe|animations,attributes,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,scripts,size|IN
texcoords|texcoords|rect|
textinsets|textinsets,insets|absinset,relinset|
texture|texture,layoutframe|animations,gradient,texcoords,anchors,color,keyvalues,scripts,size|N
texturecoordtranslation|texturecoordtranslation,animation|keyvalues,scripts|N
thumbtexture|thumbtexture|animations,gradient,texcoords,anchors,color,keyvalues,scripts,size|N
translation|translation,animation|keyvalues,scripts|N
ui|ui|actor,animation,animationgroup,font,fontfamily,include,layoutframe,scopedmodifier,script|RC
unitpositionframe|unitpositionframe,frame,layoutframe|animations,attributes,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,scripts,size|IN
viewinsets|viewinsets||
worldframe|worldframe,frame,layoutframe|animations,attributes,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,scripts,size|IN"#;

const ANNIVERSARY_DATA: &str = r#"absdimension|absdimension||
absinset|absinset||
absvalue|absvalue||
actor|actor|scripts|N
alpha|alpha,animation|keyvalues,scripts|N
anchor|anchor|offset|
anchors|anchors|anchor|
animation|animation|keyvalues,scripts|N
animationgroup|animationgroup|animation,keyvalues,scripts|NL
animations|animations|animationgroup|
archaeologydigsiteframe|archaeologydigsiteframe,frame,layoutframe|animations,attributes,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,scripts,size|IN
attribute|attribute||N
attributes|attributes|attribute|
barcolor|barcolor,color||
bartexture|bartexture|animations,gradient,texcoords,anchors,color,keyvalues,scripts,size|N
binding|binding||TN
bindings|bindings|binding,modifiedclick|R
blingtexture|blingtexture|animations,gradient,texcoords,anchors,color,keyvalues,scripts,size|N
browser|browser,frame,layoutframe|animations,attributes,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,scripts,size|IN
button|button,frame,layoutframe|buttonfont,buttontext,disabledtexture,highlighttexture,normaltexture,pushedtextoffset,pushedtexture,animations,attributes,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,scripts,size|IN
buttontext|buttontext|fontheight,shadow,anchors,color,keyvalues,scripts,size|N
checkbutton|checkbutton,button,frame,layoutframe|checkedtexture,disabledcheckedtexture,buttonfont,buttontext,disabledtexture,highlighttexture,normaltexture,pushedtextoffset,pushedtexture,animations,attributes,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,scripts,size|IN
checkedtexture|checkedtexture|animations,gradient,texcoords,anchors,color,keyvalues,scripts,size|N
checkout|checkout,frame,layoutframe|animations,attributes,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,scripts,size|IN
cinematicmodel|cinematicmodel,frame,layoutframe|animations,attributes,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,scripts,size|IN
color|color||
coloralphatexture|coloralphatexture|animations,gradient,texcoords,anchors,color,keyvalues,scripts,size|N
coloralphathumbtexture|coloralphathumbtexture|animations,gradient,texcoords,anchors,color,keyvalues,scripts,size|N
colorselect|colorselect,frame,layoutframe|coloralphatexture,coloralphathumbtexture,colorvaluetexture,colorvaluethumbtexture,colorwheeltexture,colorwheelthumbtexture,animations,attributes,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,scripts,size|IN
colorvaluetexture|colorvaluetexture|animations,gradient,texcoords,anchors,color,keyvalues,scripts,size|N
colorvaluethumbtexture|colorvaluethumbtexture|animations,gradient,texcoords,anchors,color,keyvalues,scripts,size|N
colorwheeltexture|colorwheeltexture|animations,gradient,texcoords,anchors,color,keyvalues,scripts,size|N
colorwheelthumbtexture|colorwheelthumbtexture|animations,gradient,texcoords,anchors,color,keyvalues,scripts,size|N
controlpoint|controlpoint||
controlpoints|controlpoints|controlpoint|
cooldown|cooldown,frame,layoutframe|blingtexture,edgetexture,swipetexture,animations,attributes,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,scripts,size|IN
disabledcheckedtexture|disabledcheckedtexture|animations,gradient,texcoords,anchors,color,keyvalues,scripts,size|N
disabledfont|disabledfont,buttonfont|color,shadow|N
disabledtexture|disabledtexture|animations,gradient,texcoords,anchors,color,keyvalues,scripts,size|N
dressupmodel|dressupmodel,frame,layoutframe|animations,attributes,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,scripts,size|IN
edgetexture|edgetexture|animations,gradient,texcoords,anchors,color,keyvalues,scripts,size|N
editbox|editbox,frame,layoutframe|fontstring,highlightcolor,textinsets,animations,attributes,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,scripts,size|IN
flipbook|flipbook,animation|keyvalues,scripts|N
fogofwarframe|fogofwarframe,frame,layoutframe|animations,attributes,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,scripts,size|IN
font|font|color,shadow|N
fontfamily|fontfamily|member|N
fontheight|fontheight,value|absvalue|
fontstring|fontstring,layoutframe|fontheight,shadow,anchors,color,keyvalues,scripts,size|N
fontstringheader1|fontstringheader1|fontheight,shadow,anchors,color,keyvalues,scripts,size|N
fontstringheader2|fontstringheader2|fontheight,shadow,anchors,color,keyvalues,scripts,size|N
fontstringheader3|fontstringheader3|fontheight,shadow,anchors,color,keyvalues,scripts,size|N
frame|frame,layoutframe|animations,attributes,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,scripts,size|IN
frames|frames|frame|
gametooltip|gametooltip,frame,layoutframe|animations,attributes,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,scripts,size|IN
gradient|gradient|maxcolor,mincolor|
highlightcolor|highlightcolor,color||
highlightfont|highlightfont,buttonfont|color,shadow|N
highlighttexture|highlighttexture|animations,gradient,texcoords,anchors,color,keyvalues,scripts,size|N
hitrectinsets|hitrectinsets,insets|absinset,relinset|
include|include||
keyvalue|keyvalue||
keyvalues|keyvalues|keyvalue|
layer|layer|fontstring,line,texture|
layers|layers|layer|
line|line,layoutframe|anchors,color,keyvalues,scripts,size|N
linescale|linescale,animation|origin,keyvalues,scripts|N
maskedtexture|maskedtexture||
maskedtextures|maskedtextures|maskedtexture|
masktexture|masktexture,texture,layoutframe|maskedtextures,animations,gradient,texcoords,anchors,color,keyvalues,scripts,size|N
maxcolor|maxcolor,color||
maxresize|maxresize,dimension|absdimension,reldimension|
member|member|font|
messageframe|messageframe,frame,layoutframe|fontstring,animations,attributes,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,scripts,size|IN
mincolor|mincolor,color||
minimap|minimap,frame,layoutframe|animations,attributes,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,scripts,size|IN
minresize|minresize,dimension|absdimension,reldimension|
model|model,frame,layoutframe|animations,attributes,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,scripts,size|IN
modelscene|modelscene,frame,layoutframe|viewinsets,animations,attributes,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,scripts,size|IN
modifiedclick|modifiedclick||
movieframe|movieframe,frame,layoutframe|animations,attributes,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,scripts,size|IN
normalfont|normalfont,buttonfont|color,shadow|N
normaltexture|normaltexture|animations,gradient,texcoords,anchors,color,keyvalues,scripts,size|N
offscreenframe|offscreenframe,frame,layoutframe|animations,attributes,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,scripts,size|IN
offset|offset|absdimension|
onanimfinished|onanimfinished,scripttype||T
onanimstarted|onanimstarted,scripttype||T
onarrowpressed|onarrowpressed,scripttype||T
onattributechanged|onattributechanged,scripttype||T
onbuttonupdate|onbuttonupdate,scripttype||T
onchar|onchar,scripttype||T
oncharcomposition|oncharcomposition,scripttype||T
onclick|onclick,scripttype||T
oncolorselect|oncolorselect,scripttype||T
oncooldowndone|oncooldowndone,scripttype||T
oncursorchanged|oncursorchanged,scripttype||T
ondisable|ondisable,scripttype||T
ondoubleclick|ondoubleclick,scripttype||T
ondragstart|ondragstart,scripttype||T
ondragstop|ondragstop,scripttype||T
ondressmodel|ondressmodel,scripttype||T
oneditfocusgained|oneditfocusgained,scripttype||T
oneditfocuslost|oneditfocuslost,scripttype||T
onenable|onenable,scripttype||T
onenter|onenter,scripttype||T
onenterpressed|onenterpressed,scripttype||T
onerror|onerror,scripttype||T
onescapepressed|onescapepressed,scripttype||T
onevent|onevent,scripttype||T
onexternallink|onexternallink,scripttype||T
onfinished|onfinished,scripttype||T
ongamepadbuttondown|ongamepadbuttondown,scripttype||T
ongamepadbuttonup|ongamepadbuttonup,scripttype||T
ongamepadstick|ongamepadstick,scripttype||T
onhide|onhide,scripttype||T
onhorizontalscroll|onhorizontalscroll,scripttype||T
onhyperlinkclick|onhyperlinkclick,scripttype||T
onhyperlinkenter|onhyperlinkenter,scripttype||T
onhyperlinkleave|onhyperlinkleave,scripttype||T
oninputlanguagechanged|oninputlanguagechanged,scripttype||T
onkeydown|onkeydown,scripttype||T
onkeyup|onkeyup,scripttype||T
onleave|onleave,scripttype||T
onload|onload,scripttype||T
onloop|onloop,scripttype||T
onminmaxchanged|onminmaxchanged,scripttype||T
onmodelcleared|onmodelcleared,scripttype||T
onmodelloaded|onmodelloaded,scripttype||T
onmodelloading|onmodelloading,scripttype||T
onmousedown|onmousedown,scripttype||T
onmouseup|onmouseup,scripttype||T
onmousewheel|onmousewheel,scripttype||T
onmoviefinished|onmoviefinished,scripttype||T
onpanfinished|onpanfinished,scripttype||T
onpause|onpause,scripttype||T
onplay|onplay,scripttype||T
onreceivedrag|onreceivedrag,scripttype||T
onrequestnewsize|onrequestnewsize,scripttype||T
onscrollrangechanged|onscrollrangechanged,scripttype||T
onshow|onshow,scripttype||T
onsizechanged|onsizechanged,scripttype||T
onspacepressed|onspacepressed,scripttype||T
onstop|onstop,scripttype||T
ontabpressed|ontabpressed,scripttype||T
ontextchanged|ontextchanged,scripttype||T
ontextset|ontextset,scripttype||T
ontooltipaddmoney|ontooltipaddmoney,scripttype||T
ontooltipcleared|ontooltipcleared,scripttype||T
ontooltipsetachievement|ontooltipsetachievement,scripttype||T
ontooltipsetdefaultanchor|ontooltipsetdefaultanchor,scripttype||T
ontooltipsetequipmentset|ontooltipsetequipmentset,scripttype||T
ontooltipsetframestack|ontooltipsetframestack,scripttype||T
ontooltipsetitem|ontooltipsetitem,scripttype||T
ontooltipsetquest|ontooltipsetquest,scripttype||T
ontooltipsetspell|ontooltipsetspell,scripttype||T
ontooltipsetunit|ontooltipsetunit,scripttype||T
onuimapchanged|onuimapchanged,scripttype||T
onupdate|onupdate,scripttype||T
onvaluechanged|onvaluechanged,scripttype||T
onverticalscroll|onverticalscroll,scripttype||T
origin|origin,dimension|absdimension,reldimension|
path|path,animation|controlpoints,keyvalues,scripts|N
playermodel|playermodel,frame,layoutframe|animations,attributes,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,scripts,size|IN
postclick|postclick,scripttype||T
preclick|preclick,scripttype||T
pushedfont|pushedfont,buttonfont|color,shadow|N
pushedtextoffset|pushedtextoffset|absdimension|
pushedtexture|pushedtexture|animations,gradient,texcoords,anchors,color,keyvalues,scripts,size|N
questpoiframe|questpoiframe,poiframe,frame,layoutframe|animations,attributes,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,scripts,size|IN
rect|rect||
reldimension|reldimension||
relinset|relinset||
resizebounds|resizebounds|maxresize,minresize|
rotation|rotation,animation|keyvalues,scripts|N
scale|scale,animation|origin,keyvalues,scripts|N
scenariopoiframe|scenariopoiframe,poiframe,frame,layoutframe|animations,attributes,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,scripts,size|IN
scopedmodifier|scopedmodifier|actor,animationgroup,layoutframe,script|
script|script||T
scripts|scripts|scripttype|
scrollchild|scrollchild|frame|
scrollframe|scrollframe,frame,layoutframe|scrollchild,animations,attributes,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,scripts,size|IN
shadow|shadow|color,offset|
simplehtml|simplehtml,frame,layoutframe|fontstring,fontstringheader1,fontstringheader2,fontstringheader3,animations,attributes,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,scripts,size|IN
size|size|absdimension|
slider|slider,frame,layoutframe|thumbtexture,animations,attributes,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,scripts,size|IN
statusbar|statusbar,frame,layoutframe|barcolor,bartexture,animations,attributes,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,scripts,size|IN
swipetexture|swipetexture|animations,gradient,texcoords,anchors,color,keyvalues,scripts,size|N
tabardmodel|tabardmodel,frame,layoutframe|animations,attributes,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,scripts,size|IN
texcoords|texcoords|rect|
textinsets|textinsets,insets|absinset,relinset|
texture|texture,layoutframe|animations,gradient,texcoords,anchors,color,keyvalues,scripts,size|N
texturecoordtranslation|texturecoordtranslation,animation|keyvalues,scripts|N
thumbtexture|thumbtexture|animations,gradient,texcoords,anchors,color,keyvalues,scripts,size|N
translation|translation,animation|keyvalues,scripts|N
ui|ui|actor,animation,animationgroup,font,fontfamily,include,layoutframe,scopedmodifier,script|RC
unitpositionframe|unitpositionframe,frame,layoutframe|animations,attributes,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,scripts,size|IN
viewinsets|viewinsets||
worldframe|worldframe,frame,layoutframe|animations,attributes,frames,hitrectinsets,layers,resizebounds,anchors,color,keyvalues,scripts,size|IN"#;

fn parse(data: &'static str) -> XmlProductSchema {
    let mut tags = HashMap::new();
    for line in data.lines() {
        let mut fields = line.split('|');
        let Some(name) = fields.next() else { continue };
        let supertypes = fields.next().unwrap_or("");
        let children = fields.next().unwrap_or("");
        let flags = fields.next().unwrap_or("");
        tags.insert(
            name,
            XmlTagSchema {
                supertypes: supertypes.split(',').filter(|s| !s.is_empty()).collect(),
                children: children.split(',').filter(|s| !s.is_empty()).collect(),
                root: flags.contains('R'),
                containment_warnings: flags.contains('C'),
                has_intrinsic_attr: flags.contains('I'),
                has_name_attr: flags.contains('N'),
                warns_looping: flags.contains('L'),
            },
        );
    }
    XmlProductSchema { tags }
}

static MAINLINE: OnceLock<XmlProductSchema> = OnceLock::new();
pub fn mainline() -> &'static XmlProductSchema {
    MAINLINE.get_or_init(|| parse(MAINLINE_DATA))
}

static MAINLINE_PTR: OnceLock<XmlProductSchema> = OnceLock::new();
pub fn mainline_ptr() -> &'static XmlProductSchema {
    MAINLINE_PTR.get_or_init(|| parse(MAINLINE_PTR_DATA))
}

static FOREVER: OnceLock<XmlProductSchema> = OnceLock::new();
pub fn forever() -> &'static XmlProductSchema {
    FOREVER.get_or_init(|| parse(FOREVER_DATA))
}

static CLASSIC: OnceLock<XmlProductSchema> = OnceLock::new();
pub fn classic() -> &'static XmlProductSchema {
    CLASSIC.get_or_init(|| parse(CLASSIC_DATA))
}

static CLASSIC_ERA: OnceLock<XmlProductSchema> = OnceLock::new();
pub fn classic_era() -> &'static XmlProductSchema {
    CLASSIC_ERA.get_or_init(|| parse(CLASSIC_ERA_DATA))
}

static ANNIVERSARY: OnceLock<XmlProductSchema> = OnceLock::new();
pub fn anniversary() -> &'static XmlProductSchema {
    ANNIVERSARY.get_or_init(|| parse(ANNIVERSARY_DATA))
}

const MAINLINE_SCRIPT_TYPES: &str = "OnAnimFinished,OnAnimStarted,OnArrowPressed,OnAttributeChanged,OnButtonUpdate,OnChar,OnCharComposition,OnClick,OnColorSelect,OnCooldownDone,OnCursorChanged,OnDisable,OnDoubleClick,OnDragStart,OnDragStop,OnDressModel,OnEditFocusGained,OnEditFocusLost,OnEnable,OnEnter,OnEnterPressed,OnError,OnEscapePressed,OnEvent,OnExternalLink,OnFinished,OnGamePadButtonDown,OnGamePadButtonUp,OnGamePadStick,OnHide,OnHorizontalScroll,OnHyperlinkClick,OnHyperlinkEnter,OnHyperlinkLeave,OnInputLanguageChanged,OnKeyDown,OnKeyUp,OnLeave,OnLoad,OnLoop,OnMinMaxChanged,OnModelCleared,OnModelLoaded,OnModelLoading,OnMouseDown,OnMouseUp,OnMouseWheel,OnMovieFinished,OnPanFinished,OnPause,OnPlay,OnReceiveDrag,OnRequestNewSize,OnScrollRangeChanged,OnShow,OnSizeChanged,OnSpacePressed,OnStop,OnTabPressed,OnTextChanged,OnTextSet,OnTooltipCleared,OnTooltipSetDefaultAnchor,OnTooltipSetFramestack,OnUiMapChanged,OnUpdate,OnValueChanged,OnVerticalScroll,PostClick,PreClick";
const MAINLINE_WARNERS: &str = "fontstring,line,texture,vectorgraphics,worldframe";
const MAINLINE_RUNTIME: ProductRuntime = ProductRuntime {
    bare_script_warning: true,
    duplicate_file_load: true,
    script_error: false,
    create_frame_taint: true,
};

const MAINLINE_PTR_SCRIPT_TYPES: &str = "OnAnimFinished,OnAnimStarted,OnArrowPressed,OnAttributeChanged,OnButtonUpdate,OnChar,OnCharComposition,OnClick,OnColorSelect,OnCooldownDone,OnCursorChanged,OnDisable,OnDoubleClick,OnDragStart,OnDragStop,OnDressModel,OnEditFocusGained,OnEditFocusLost,OnEnable,OnEnter,OnEnterPressed,OnError,OnEscapePressed,OnEvent,OnExternalLink,OnFinished,OnGamePadButtonDown,OnGamePadButtonUp,OnGamePadStick,OnHide,OnHorizontalScroll,OnHyperlinkClick,OnHyperlinkEnter,OnHyperlinkLeave,OnInputLanguageChanged,OnKeyDown,OnKeyUp,OnLeave,OnLoad,OnLoop,OnMinMaxChanged,OnModelCleared,OnModelLoaded,OnModelLoading,OnMouseDown,OnMouseUp,OnMouseWheel,OnMovieFinished,OnPanFinished,OnPause,OnPlay,OnReceiveDrag,OnRequestNewSize,OnScrollRangeChanged,OnShow,OnSignal,OnSizeChanged,OnSpacePressed,OnStop,OnTabPressed,OnTextChanged,OnTextSet,OnTooltipCleared,OnTooltipSetDefaultAnchor,OnTooltipSetFramestack,OnUiMapChanged,OnUpdate,OnValueChanged,OnVerticalScroll,PostClick,PreClick";
const MAINLINE_PTR_WARNERS: &str = "fontstring,line,texture,vectorgraphics,worldframe";
const MAINLINE_PTR_RUNTIME: ProductRuntime = ProductRuntime {
    bare_script_warning: true,
    duplicate_file_load: true,
    script_error: true,
    create_frame_taint: true,
};

const FOREVER_SCRIPT_TYPES: &str = "OnAnimFinished,OnAnimStarted,OnArrowPressed,OnAttributeChanged,OnButtonUpdate,OnChar,OnCharComposition,OnClick,OnColorSelect,OnCooldownDone,OnCursorChanged,OnDisable,OnDoubleClick,OnDragStart,OnDragStop,OnDressModel,OnEditFocusGained,OnEditFocusLost,OnEnable,OnEnter,OnEnterPressed,OnError,OnEscapePressed,OnEvent,OnExternalLink,OnFinished,OnGamePadButtonDown,OnGamePadButtonUp,OnGamePadStick,OnHide,OnHorizontalScroll,OnHyperlinkClick,OnHyperlinkEnter,OnHyperlinkLeave,OnInputLanguageChanged,OnKeyDown,OnKeyUp,OnLeave,OnLoad,OnLoop,OnMinMaxChanged,OnModelCleared,OnModelLoaded,OnModelLoading,OnMouseDown,OnMouseUp,OnMouseWheel,OnMovieFinished,OnPanFinished,OnPause,OnPlay,OnReceiveDrag,OnRequestNewSize,OnScrollRangeChanged,OnShow,OnSizeChanged,OnSpacePressed,OnStop,OnTabPressed,OnTextChanged,OnTextSet,OnTooltipCleared,OnTooltipSetDefaultAnchor,OnTooltipSetFramestack,OnUiMapChanged,OnUpdate,OnValueChanged,OnVerticalScroll,PostClick,PreClick";
const FOREVER_WARNERS: &str = "fontstring,line,texture,vectorgraphics,worldframe";
const FOREVER_RUNTIME: ProductRuntime = ProductRuntime {
    bare_script_warning: true,
    duplicate_file_load: false,
    script_error: false,
    create_frame_taint: true,
};

const CLASSIC_SCRIPT_TYPES: &str = "OnAnimFinished,OnAnimStarted,OnArrowPressed,OnAttributeChanged,OnButtonUpdate,OnChar,OnCharComposition,OnClick,OnColorSelect,OnCooldownDone,OnCursorChanged,OnDisable,OnDoubleClick,OnDragStart,OnDragStop,OnDressModel,OnEditFocusGained,OnEditFocusLost,OnEnable,OnEnter,OnEnterPressed,OnError,OnEscapePressed,OnEvent,OnExternalLink,OnFinished,OnGamePadButtonDown,OnGamePadButtonUp,OnGamePadStick,OnHide,OnHorizontalScroll,OnHyperlinkClick,OnHyperlinkEnter,OnHyperlinkLeave,OnInputLanguageChanged,OnKeyDown,OnKeyUp,OnLeave,OnLoad,OnLoop,OnMinMaxChanged,OnModelCleared,OnModelLoaded,OnModelLoading,OnMouseDown,OnMouseUp,OnMouseWheel,OnMovieFinished,OnPanFinished,OnPause,OnPlay,OnReceiveDrag,OnRequestNewSize,OnScrollRangeChanged,OnShow,OnSizeChanged,OnSpacePressed,OnStop,OnTabPressed,OnTextChanged,OnTextSet,OnTooltipAddMoney,OnTooltipCleared,OnTooltipSetAchievement,OnTooltipSetDefaultAnchor,OnTooltipSetEquipmentSet,OnTooltipSetFramestack,OnTooltipSetItem,OnTooltipSetQuest,OnTooltipSetSpell,OnTooltipSetUnit,OnUiMapChanged,OnUpdate,OnValueChanged,OnVerticalScroll,PostClick,PreClick";
const CLASSIC_WARNERS: &str =
    "archaeologydigsiteframe,fontstring,line,questpoiframe,scenariopoiframe,texture,worldframe";
const CLASSIC_RUNTIME: ProductRuntime = ProductRuntime {
    bare_script_warning: false,
    duplicate_file_load: false,
    script_error: false,
    create_frame_taint: false,
};

const CLASSIC_ERA_SCRIPT_TYPES: &str = "OnAnimFinished,OnAnimStarted,OnArrowPressed,OnAttributeChanged,OnButtonUpdate,OnChar,OnCharComposition,OnClick,OnColorSelect,OnCooldownDone,OnCursorChanged,OnDisable,OnDoubleClick,OnDragStart,OnDragStop,OnDressModel,OnEditFocusGained,OnEditFocusLost,OnEnable,OnEnter,OnEnterPressed,OnError,OnEscapePressed,OnEvent,OnExternalLink,OnFinished,OnGamePadButtonDown,OnGamePadButtonUp,OnGamePadStick,OnHide,OnHorizontalScroll,OnHyperlinkClick,OnHyperlinkEnter,OnHyperlinkLeave,OnInputLanguageChanged,OnKeyDown,OnKeyUp,OnLeave,OnLoad,OnLoop,OnMinMaxChanged,OnModelCleared,OnModelLoaded,OnModelLoading,OnMouseDown,OnMouseUp,OnMouseWheel,OnMovieFinished,OnPanFinished,OnPause,OnPlay,OnReceiveDrag,OnRequestNewSize,OnScrollRangeChanged,OnShow,OnSizeChanged,OnSpacePressed,OnStop,OnTabPressed,OnTextChanged,OnTextSet,OnTooltipAddMoney,OnTooltipCleared,OnTooltipSetAchievement,OnTooltipSetDefaultAnchor,OnTooltipSetEquipmentSet,OnTooltipSetFramestack,OnTooltipSetItem,OnTooltipSetQuest,OnTooltipSetSpell,OnTooltipSetUnit,OnUiMapChanged,OnUpdate,OnValueChanged,OnVerticalScroll,PostClick,PreClick";
const CLASSIC_ERA_WARNERS: &str =
    "archaeologydigsiteframe,fontstring,line,questpoiframe,scenariopoiframe,texture,worldframe";
const CLASSIC_ERA_RUNTIME: ProductRuntime = ProductRuntime {
    bare_script_warning: false,
    duplicate_file_load: false,
    script_error: false,
    create_frame_taint: false,
};

const ANNIVERSARY_SCRIPT_TYPES: &str = "OnAnimFinished,OnAnimStarted,OnArrowPressed,OnAttributeChanged,OnButtonUpdate,OnChar,OnCharComposition,OnClick,OnColorSelect,OnCooldownDone,OnCursorChanged,OnDisable,OnDoubleClick,OnDragStart,OnDragStop,OnDressModel,OnEditFocusGained,OnEditFocusLost,OnEnable,OnEnter,OnEnterPressed,OnError,OnEscapePressed,OnEvent,OnExternalLink,OnFinished,OnGamePadButtonDown,OnGamePadButtonUp,OnGamePadStick,OnHide,OnHorizontalScroll,OnHyperlinkClick,OnHyperlinkEnter,OnHyperlinkLeave,OnInputLanguageChanged,OnKeyDown,OnKeyUp,OnLeave,OnLoad,OnLoop,OnMinMaxChanged,OnModelCleared,OnModelLoaded,OnModelLoading,OnMouseDown,OnMouseUp,OnMouseWheel,OnMovieFinished,OnPanFinished,OnPause,OnPlay,OnReceiveDrag,OnRequestNewSize,OnScrollRangeChanged,OnShow,OnSizeChanged,OnSpacePressed,OnStop,OnTabPressed,OnTextChanged,OnTextSet,OnTooltipAddMoney,OnTooltipCleared,OnTooltipSetAchievement,OnTooltipSetDefaultAnchor,OnTooltipSetEquipmentSet,OnTooltipSetFramestack,OnTooltipSetItem,OnTooltipSetQuest,OnTooltipSetSpell,OnTooltipSetUnit,OnUiMapChanged,OnUpdate,OnValueChanged,OnVerticalScroll,PostClick,PreClick";
const ANNIVERSARY_WARNERS: &str =
    "archaeologydigsiteframe,fontstring,line,questpoiframe,scenariopoiframe,texture,worldframe";
const ANNIVERSARY_RUNTIME: ProductRuntime = ProductRuntime {
    bare_script_warning: false,
    duplicate_file_load: false,
    script_error: false,
    create_frame_taint: false,
};

pub struct ProductRuntime {
    pub bare_script_warning: bool,
    pub duplicate_file_load: bool,
    pub script_error: bool,
    pub create_frame_taint: bool,
}

fn active_variant() -> (&'static str, &'static str, &'static ProductRuntime) {
    match crate::client_profile::ACTIVE {
        crate::client_profile::ClientProfile::Retail => {
            (MAINLINE_SCRIPT_TYPES, MAINLINE_WARNERS, &MAINLINE_RUNTIME)
        }
        crate::client_profile::ClientProfile::Ptr => (
            MAINLINE_PTR_SCRIPT_TYPES,
            MAINLINE_PTR_WARNERS,
            &MAINLINE_PTR_RUNTIME,
        ),
        crate::client_profile::ClientProfile::Wrath => {
            (CLASSIC_SCRIPT_TYPES, CLASSIC_WARNERS, &CLASSIC_RUNTIME)
        }
        crate::client_profile::ClientProfile::Mists => {
            (CLASSIC_SCRIPT_TYPES, CLASSIC_WARNERS, &CLASSIC_RUNTIME)
        }
        crate::client_profile::ClientProfile::Era => (
            CLASSIC_ERA_SCRIPT_TYPES,
            CLASSIC_ERA_WARNERS,
            &CLASSIC_ERA_RUNTIME,
        ),
        crate::client_profile::ClientProfile::Anniversary => (
            ANNIVERSARY_SCRIPT_TYPES,
            ANNIVERSARY_WARNERS,
            &ANNIVERSARY_RUNTIME,
        ),
        crate::client_profile::ClientProfile::WowForever => {
            (FOREVER_SCRIPT_TYPES, FOREVER_WARNERS, &FOREVER_RUNTIME)
        }
    }
}

pub fn runtime() -> &'static ProductRuntime {
    active_variant().2
}

pub fn has_script_type(name: &str) -> bool {
    active_variant().0.split(',').any(|entry| entry == name)
}

pub fn warns_unknown_type(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    active_variant().1.split(',').any(|entry| entry == lower)
}

pub fn active() -> &'static XmlProductSchema {
    match crate::client_profile::ACTIVE {
        crate::client_profile::ClientProfile::Retail => mainline(),
        crate::client_profile::ClientProfile::Ptr => mainline_ptr(),
        crate::client_profile::ClientProfile::Wrath => classic(),
        crate::client_profile::ClientProfile::Mists => classic(),
        crate::client_profile::ClientProfile::Era => classic_era(),
        crate::client_profile::ClientProfile::Anniversary => anniversary(),
        crate::client_profile::ClientProfile::WowForever => forever(),
    }
}
