use serde::{Deserialize, Serialize};
use web_sys::HtmlInputElement;
use yew::prelude::*;
use yew_agent::{Bridge, Bridged};

use crate::services::event_bus::EventBus;
use crate::{services::websocket::WebsocketService, User};

pub enum Msg {
    HandleMsg(String),
    SubmitMessage,
}

#[derive(Deserialize)]
struct MessageData {
    from: String,
    message: String,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum MsgTypes {
    Users,
    Register,
    Message,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct WebSocketMessage {
    message_type: MsgTypes,
    data_array: Option<Vec<String>>,
    data: Option<String>,
}

#[derive(Clone)]
struct UserProfile {
    name: String,
    avatar: String,
}

pub struct Chat {
    users: Vec<UserProfile>,
    chat_input: NodeRef,
    _producer: Box<dyn Bridge<EventBus>>,
    wss: WebsocketService,
    messages: Vec<MessageData>,
}
impl Component for Chat {
    type Message = Msg;
    type Properties = ();

    fn create(ctx: &Context<Self>) -> Self {
        let (user, _) = ctx
            .link()
            .context::<User>(Callback::noop())
            .expect("context to be set");
        let wss = WebsocketService::new();
        let username = user.username.borrow().clone();

        let message = WebSocketMessage {
            message_type: MsgTypes::Register,
            data: Some(username.to_string()),
            data_array: None,
        };

        if let Ok(_) = wss
            .tx
            .clone()
            .try_send(serde_json::to_string(&message).unwrap())
        {
            log::debug!("message sent successfully");
        }

        Self {
            users: vec![],
            messages: vec![],
            chat_input: NodeRef::default(),
            wss,
            _producer: EventBus::bridge(ctx.link().callback(Msg::HandleMsg)),
        }
    }

    fn update(&mut self, _ctx: &Context<Self>, msg: Self::Message) -> bool {
        match msg {
            Msg::HandleMsg(s) => {
                let msg: WebSocketMessage = serde_json::from_str(&s).unwrap();
                match msg.message_type {
                    MsgTypes::Users => {
                        let users_from_message = msg.data_array.unwrap_or_default();
                        self.users = users_from_message
                            .iter()
                            .map(|u| UserProfile {
                                name: u.into(),
                                avatar: format!(
                                    "https://avatars.dicebear.com/api/adventurer-neutral/{}.svg",
                                    u
                                )
                                .into(),
                            })
                            .collect();
                        return true;
                    }
                    MsgTypes::Message => {
                        let message_data: MessageData =
                            serde_json::from_str(&msg.data.unwrap()).unwrap();
                        self.messages.push(message_data);
                        return true;
                    }
                    _ => {
                        return false;
                    }
                }
            }
            Msg::SubmitMessage => {
                let input = self.chat_input.cast::<HtmlInputElement>();
                if let Some(input) = input {
                    let message = WebSocketMessage {
                        message_type: MsgTypes::Message,
                        data: Some(input.value()),
                        data_array: None,
                    };
                    if let Err(e) = self
                        .wss
                        .tx
                        .clone()
                        .try_send(serde_json::to_string(&message).unwrap())
                    {
                        log::debug!("error sending to channel: {:?}", e);
                    }
                    input.set_value("");
                };
                false
            }
        }
    }

    fn view(&self, ctx: &Context<Self>) -> Html {
        let submit = ctx.link().callback(|_| Msg::SubmitMessage);
        let (user, _) = ctx.link().context::<crate::User>(Callback::noop()).expect("context");
        let current_user = user.username.borrow().clone();

        html! {
            <div class="flex w-screen h-screen bg-gray-900">
                <div class="flex-none w-64 h-screen bg-gradient-to-b from-gray-800 to-gray-900 shadow-xl overflow-y-auto">
                    <div class="sticky top-0 bg-gradient-to-r from-purple-600 to-blue-600 p-4 shadow-lg">
                        <h2 class="text-xl font-bold text-white flex items-center gap-2">
                            {"👥"} {format!("Connected Users ({})", self.users.len())}
                        </h2>
                    </div>
                    <div class="p-2">
                        {
                            self.users.clone().iter().map(|u| {
                                let is_current = u.name == current_user;
                                html!{
                                    <div class={classes!("flex", "m-2", "bg-gray-700", "hover:bg-gray-600", "rounded-lg", "p-3", "cursor-pointer", "transition", "duration-200", if is_current { "ring-2 ring-yellow-400" } else { "" })}>
                                        <div class="relative">
                                            <img class="w-10 h-10 rounded-full border-2 border-gray-600" src={u.avatar.clone()} alt="avatar"/>
                                            <div class="absolute bottom-0 right-0 w-3 h-3 bg-green-400 rounded-full border-2 border-gray-700 online-indicator"></div>
                                        </div>
                                        <div class="flex-grow p-2">
                                            <div class="flex text-xs justify-between items-center">
                                                <div class="font-bold text-white">{u.name.clone()}</div>
                                                if is_current {
                                                    <span class="text-xs bg-yellow-400 text-gray-800 px-2 py-1 rounded-full font-bold">{"You"}</span>
                                                }
                                            </div>
                                            <div class="text-xs text-gray-300 mt-1">
                                                {"💬 Online"}
                                            </div>
                                        </div>
                                    </div>
                                }
                            }).collect::<Html>()
                        }
                    </div>
                </div>

                <div class="grow h-screen flex flex-col bg-gray-800">
                    <div class="w-full bg-gradient-to-r from-purple-600 via-blue-600 to-cyan-600 shadow-lg">
                        <div class="p-4 flex items-center justify-between">
                            <div>
                                <h1 class="text-2xl font-bold text-white flex items-center gap-2">
                                    {"✨ YewChat Conversation Room ✨"}
                                </h1>
                                <p class="text-sm text-purple-100">{"Real-time creative communication"}</p>
                            </div>
                            <div class="text-4xl">{"💬"}</div>
                        </div>
                    </div>

                    <div class="w-full flex-grow overflow-y-auto p-6 space-y-4">
                        if self.messages.is_empty() {
                            <div class="flex flex-col items-center justify-center h-full text-gray-400">
                                <div class="text-6xl mb-4">{"👋"}</div>
                                <p class="text-xl font-semibold">{"Welcome to YewChat!"}</p>
                                <p class="text-sm mt-2">{"Start typing to begin the conversation..."}</p>
                                <p class="text-xs mt-4 text-gray-500">{"💡 Tip: Share links ending in .gif to send animated GIFs!"}</p>
                            </div>
                        } else {
                            {
                                self.messages.iter().map(|m| {
                                    let user = self.users.iter().find(|u| u.name == m.from);
                                    let is_own_message = m.from == current_user;
                                    
                                    if let Some(user_profile) = user {
                                        html!{
                                            <div class={classes!("flex", "message-animate", if is_own_message { "justify-end" } else { "justify-start" })}>
                                                if !is_own_message {
                                                    <img class="w-8 h-8 rounded-full mr-3 border-2 border-purple-500" src={user_profile.avatar.clone()} alt="avatar"/>
                                                }
                                                <div class={classes!("max-w-xs", "rounded-2xl", "px-4", "py-2", "shadow-md", if is_own_message { 
                                                    "bg-gradient-to-r from-blue-500 to-blue-600 text-white rounded-br-none" 
                                                } else { 
                                                    "bg-gray-700 text-gray-100 rounded-bl-none" 
                                                })}>
                                                    if !is_own_message {
                                                        <div class="text-xs font-bold text-purple-300 mb-1">
                                                            {m.from.clone()}
                                                        </div>
                                                    }
                                                    <div class="text-sm break-words">
                                                        if m.message.ends_with(".gif") {
                                                            <img class="rounded-lg max-w-xs mt-2" src={m.message.clone()}/>
                                                        } else {
                                                            {m.message.clone()}
                                                        }
                                                    </div>
                                                </div>
                                                if is_own_message {
                                                    <img class="w-8 h-8 rounded-full ml-3 border-2 border-blue-500" src={user_profile.avatar.clone()} alt="avatar"/>
                                                }
                                            </div>
                                        }
                                    } else {
                                        html! { <></> }
                                    }
                                }).collect::<Html>()
                            }
                        }
                    </div>

                    <div class="w-full bg-gray-700 border-t-2 border-gray-600 flex px-4 py-3 gap-3 items-center">
                        <input 
                            ref={self.chat_input.clone()} 
                            type="text" 
                            placeholder="💭 Share your creative message..." 
                            class="block flex-grow py-3 pl-4 bg-gray-600 text-white rounded-full outline-none focus:bg-gray-500 focus:ring-2 focus:ring-purple-500 transition" 
                            name="message" 
                            required=true 
                        />
                        <button 
                            onclick={submit} 
                            class="p-3 shadow-lg bg-gradient-to-r from-purple-500 to-blue-500 hover:from-purple-600 hover:to-blue-600 w-11 h-11 rounded-full flex justify-center items-center text-white hover:scale-110 transition duration-200 transform"
                            title="Send message"
                        >
                            <svg viewBox="0 0 24 24" xmlns="http://www.w3.org/2000/svg" class="fill-white w-5 h-5">
                                <path d="M0 0h24v24H0z" fill="none"></path>
                                <path d="M2.01 21L23 12 2.01 3 2 10l15 2-15 2z"></path>
                            </svg>
                        </button>
                    </div>
                </div>
            </div>
        }
    }
}