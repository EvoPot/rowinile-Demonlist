use yew::prelude::*;

#[derive(Properties, PartialEq, Clone)]
struct LevelProps {
    num: String,
    title: String,
    completion_link: String,
    number: String,
    placement: String,
    personal_placement: String,
    rating: String,
    experience: String,
    enjoyment: String,
    attempts: String,
    worst_fails: String,
    hardest_parts: String,
    easiest_parts: String,
    img: String,
    active: UseStateHandle<bool>, // Whether or not the level is active
    cb: Callback<()>,             // Callback to turn every level into false
}

#[component]
fn Level(props: &LevelProps) -> Html {
    let LevelProps {
        num,
        title,
        completion_link,
        number,
        placement,
        personal_placement,
        rating,
        experience,
        enjoyment,
        attempts,
        worst_fails,
        hardest_parts,
        easiest_parts,
        img,
        active,
        cb,
    } = props;
    let onclick = {
        let active = active.clone();
        let cb = cb.clone();
        move |_| {
            if *active {
                active.set(false);
            } else {
                cb.emit(());
                active.set(true);
            }
        }
    };
    html! {
        <>
            <div id={num.clone()} onclick={onclick} class={classes!("list-level","row",if **active {"active"} else {""})}>
                <div class={classes!("list-level-placement","col-2")}>
                    <span>{format!("#{}",num.clone())}</span>
                </div>
                <div class={"list-level-background-image col-10"} style={format!("background-image : url({})",img.clone())}>
                    <span class={"list-level-title shadow"}>{title.clone()}</span>
                </div>
            </div>
            <div id={format!("list-level-details-{}",num.clone())} class={classes!("col-12","list-level-details",if **active { "show" } else { "" })}>
                <span>
                    {"Completion Video: "}<strong><a href={completion_link.clone()} target={"_blank"}>{"Click Me"}</a></strong>
                </span>
                <span>
                    {"Extreme Demon: "}<strong>{format!("#{}",number.clone())}</strong>
                </span>
                <span>
                    {"Placement on Demon List When Beaten: "}<strong>{format!("#{}",placement.clone())}</strong>
                </span>
                <span>
                    {"Placement on Personal Demon List When Beaten: "}<strong>{format!("#{}",personal_placement.clone())}</strong>
                </span>
                <span>
                    {"Level Rating: "}<strong>{rating.clone()}</strong>
                </span>
                <span>
                    {"Experience: "}<strong>{experience.clone()}</strong>
                </span>
                <span>
                    {"Enjoyment: "}<strong>{enjoyment.clone()}</strong>
                </span>
                <span>
                    {"Attempts: "}<strong>{attempts.clone()}</strong>
                </span>
                <span>
                    {"Worst Fails: "}<strong>{worst_fails.clone()}</strong>
                </span>
                <span>
                    {"Hardest Part(s): "}<strong>{hardest_parts.clone()}</strong>
                </span>
                <span>
                    {"Easiest Part(s): "}<strong>{easiest_parts.clone()}</strong>
                </span>
            </div>
        </>
    }
}

#[component]
pub fn Levels() -> Html {
    let state_1 = use_state(|| false);
    let state_2 = use_state(|| false);
    let state_3 = use_state(|| false);
    let state_4 = use_state(|| false);
    let state_5 = use_state(|| false);
    let state_6 = use_state(|| false);
    let state_7 = use_state(|| false);
    let state_8 = use_state(|| false);
    let state_9 = use_state(|| false);
    let state_10 = use_state(|| false);
    let state_11 = use_state(|| false);

    let cb = {
        let state_1 = state_1.clone();
        let state_2 = state_2.clone();
        let state_3 = state_3.clone();
        let state_4 = state_4.clone();
        let state_5 = state_5.clone();
        let state_6 = state_6.clone();
        let state_7 = state_7.clone();
        let state_8 = state_8.clone();
        let state_9 = state_9.clone();
        let state_10 = state_10.clone();
        let state_11 = state_11.clone();
        Callback::from({
            move |_| {
                state_1.set(false);
                state_2.set(false);
                state_3.set(false);
                state_4.set(false);
                state_5.set(false);
                state_6.set(false);
                state_7.set(false);
                state_8.set(false);
                state_9.set(false);
                state_10.set(false);
                state_11.set(false);
            }
        })
    };

    html! {
        <>
            <Level num={"1"} title={"Midnight by zYuko"} completion_link={"https://youtu.be/vFh--H8HSJU"} number={"8"} placement={"38"} personal_placement={"1"} rating={"8/10"} experience={"6/10"} enjoyment={"8/10"} attempts={"66275"} worst_fails={"94%, 85%"} hardest_parts={"28-31, 40-50, 57-60, 65, 78"} easiest_parts={"0-28, 81-100"} img={"img/midnight.png"} active={state_1} cb={cb.clone()}/>
            <Level num={"2"} title={"Starlight Summit by hazelmrow"} completion_link={"https://youtu.be/1hbvPzbMG3Q"} number={"11"} placement={"91"} personal_placement={"2"} rating={"8/10"} experience={"0/10"} enjoyment={"5/10"} attempts={"19269"} worst_fails={"80% x2, 78%"} hardest_parts={"the level"} easiest_parts={""} img={"img/starlight.png"} active={state_2} cb={cb.clone()}/>
            <Level num={"3"} title={"Starlit Stroll by Enfur"} completion_link={"https://youtu.be/w0UNwmrgOt8"} number={"10"} placement={"84"} personal_placement={"2"} rating={"9/10"} experience={"10/10"} enjoyment={"8/10"} attempts={"10935 (153 for rebeat)"} worst_fails={"100%, 86%, 79%"} hardest_parts={"35-45, 60-68"} easiest_parts={"0-11, 68-76"} img={"img/starlit.png"} active={state_3} cb={cb.clone()}/>
            <Level num={"4"} title={"Sky Shredder by dorvict"} completion_link={"https://youtu.be/Mn6JugEwMHk"} number={"7"} placement={"73"} personal_placement={"1"} rating={"10/10"} experience={"10/10"} enjoyment={"9/10"} attempts={"19753"} worst_fails={"86%, 77%, 70%"} hardest_parts={"18-23, 27, 39-52, 70-86"} easiest_parts={"9-15, 52-70"} img={"img/skyShredder.png"} active={state_4} cb={cb.clone()}/>
            <Level num={"5"} title={"RUST by neigefeu"} completion_link={"https://youtu.be/82rnpDKG45Q"} number={"2"} placement={"79"} personal_placement={"1"} rating={"8/10"} experience={"7/10"} enjoyment={"9/10"} attempts={"17507"} worst_fails={"95% x3, 94%, 88%, 86% x2"} hardest_parts={"0-17, 24-27, 76-100"} easiest_parts={"43-76"} img={"img/rust.png"} active={state_5} cb={cb.clone()}/>
            <Level num={"6"} title={"Lucid Nightmares by CairoX"} completion_link={"https://youtu.be/Pof6tfPB3pA"} number={"2"} placement={"79"} personal_placement={"1"} rating={"6/10"} experience={"3/10"} enjoyment={"5/10"} attempts={"56244"} worst_fails={"90%, 75% x4, 74% x2, 72% x3"} hardest_parts={"2-7, 50-66, 72-75"} easiest_parts={"40-50, 7-18"} img={"img/lucidNightmares.png"} active={state_6} cb={cb.clone()}/>
            <Level num={"7"} title={"The Rupture by Ka1ns"} completion_link={"https://youtu.be/O90XpWzvoxQ"} number={"5"} placement={"103"} personal_placement={"3"} rating={"7/10"} experience={"7/10"} enjoyment={"7/10"} attempts={"14690"} worst_fails={"71% x3, 70%, 62% x2"} hardest_parts={"11-13, 34-36, 45-50, 69-72"} easiest_parts={"18-27, 30-34, 54-65, 81-100"} img={"img/theRupture.png"} active={state_7} cb={cb.clone()}/>
            <Level num={"8"} title={"Sazerix by Zeptrus"} completion_link={"https://youtu.be/9BGKB-diLHM"} number={"3"} placement={"110"} personal_placement={"2"} rating={"8/10"} experience={"9/10"} enjoyment={"8/10"} attempts={"10620"} worst_fails={"76%, 71%, 70%"} hardest_parts={"17-32, 0-17 (in that order)"} easiest_parts={"50-66"} img={"img/sazerix.png"} active={state_8} cb={cb.clone()}/>
            <Level num={"9"} title={"Endless Dream by DreamTide"} completion_link={"https://youtu.be/jGplXh3pZDo"} number={"6"} placement={"N/A"} personal_placement={"5"} rating={"10/10"} experience={"10/10"} enjoyment={"10/10"} attempts={"?"} worst_fails={"50%, 49%"} hardest_parts={"0-23, 32-34, 85-100"} easiest_parts={"23-32, 36-65"} img={"img/endlessDream.png"} active={state_9} cb={cb.clone()}/>
            <Level num={"10"} title={"Bloodbath by Riot"} completion_link={"https://youtu.be/t0yCY1tKMhU"} number={"1"} placement={"N/A"} personal_placement={"1"} rating={"4/10"} experience={"5/10"} enjoyment={"1/10"} attempts={"6022+"} worst_fails={"N/A"} hardest_parts={"N/A"} easiest_parts={"N/A"} img={"img/bloodbath.png"} active={state_10} cb={cb.clone()}/>
            <Level num={"11"} title={"Hidden in The Sand"} completion_link={"https://youtu.be/dQw4w9WgXcQ"} number={"9"} placement={"N/A"} personal_placement={"9"} rating={"3/10"} experience={"5/10"} enjoyment={"5/10"} attempts={"N/A"} worst_fails={"N/A"} hardest_parts={"N/A"} easiest_parts={"N/A"} img={"img/hiddenInTheSand.png"} active={state_11} cb={cb.clone()}/>
        </>
    }
}
