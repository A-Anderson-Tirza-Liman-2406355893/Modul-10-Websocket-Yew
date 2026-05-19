use web_sys::HtmlInputElement;
use yew::functional::*;
use yew::prelude::*;
use yew_router::prelude::*;

use crate::Route;
use crate::User;

#[function_component(Login)]
pub fn login() -> Html {
    let username = use_state(|| String::new());
    let user = use_context::<User>().expect("No context found.");

    let oninput = {
        let current_username = username.clone();

        Callback::from(move |e: InputEvent| {
            let input: HtmlInputElement = e.target_unchecked_into();
            current_username.set(input.value());
        })
    };

    let onclick = {
        let username = username.clone();
        let user = user.clone();
        Callback::from(move |_| *user.username.borrow_mut() = (*username).clone())
    };

    html! {
       <div class="w-screen h-screen bg-gradient-to-br from-purple-600 via-blue-500 to-cyan-400 flex flex-col">
            <div class="w-full h-32 bg-gradient-to-r from-indigo-600 to-purple-600 shadow-lg flex items-center justify-center">
                <div class="text-center">
                    <div class="text-5xl mb-2">{"💬"}</div>
                    <h1 class="text-4xl font-bold text-white">{"YewChat"}</h1>
                    <p class="text-sm text-purple-200 mt-1">{"Connect. Chat. Create."}</p>
                </div>
            </div>
            <div class="flex-grow flex flex-col justify-center items-center">
                <div class="bg-white rounded-2xl shadow-2xl p-10 backdrop-blur-lg bg-opacity-95 max-w-md w-11/12">
                    <div class="text-center mb-8">
                        <h2 class="text-3xl font-bold text-gray-800 mb-2">{"Welcome! 👋"}</h2>
                        <p class="text-gray-500">{"Enter your username to join the conversation"}</p>
                    </div>
                    <form class="flex flex-col gap-4">
                        <input {oninput} class="rounded-xl p-4 border-2 border-gray-200 text-gray-800 bg-gray-50 focus:border-purple-500 focus:bg-white outline-none transition duration-300" placeholder="Your creative username..." />
                        <Link<Route> to={Route::Chat}> 
                            <button {onclick} disabled={username.len()<1} class="w-full py-3 rounded-xl bg-gradient-to-r from-purple-500 to-pink-500 text-white font-bold uppercase hover:shadow-lg hover:scale-105 transition duration-200 disabled:opacity-50 disabled:cursor-not-allowed" >
                                {if username.len() < 1 { "Enter a username" } else { "🚀 Let's Chat!" }}
                            </button>
                        </Link<Route>>
                    </form>
                    <div class="mt-6 pt-6 border-t border-gray-200 text-center text-sm text-gray-500">
                        <p>{"Connect with friends in real-time"}</p>
                    </div>
                </div>
            </div>
        </div>
    }
}