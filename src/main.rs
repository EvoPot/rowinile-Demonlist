use yew::prelude::*;

pub mod level;
use level::Levels;

#[component]
fn App() -> Html {
    html! {
        <div id={"list-levels"} class={"container"}>
            <div id={"cube"}>
                <img src={"img/cube_35.png"} alt={"rowinile icon"}/>
                <span>{"hey!"}</span>
            </div>
            <Levels/>
        </div>
    }
}

fn main() {
    println!("Hello, world!");
    yew::Renderer::<App>::new().render();
}
