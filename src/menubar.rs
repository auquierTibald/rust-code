use gpui_component::{button::Button, menu::DropdownMenu};
use gpui_kit::{
    Action, Context, IntoElement, ParentElement, Render, SharedString, Styled, Window, div,
};

pub struct Menu {
    entries: Vec<(SharedString, Box<dyn Action>)>,
}

struct MenuBuilder {
    entries: Vec<(SharedString, Box<dyn Action>)>,
}

pub struct MenuBar {
    menus: Vec<(SharedString, Menu)>,
}

impl MenuBuilder {
    fn new() -> Self {
        MenuBuilder {
            entries: Vec::new(),
        }
    }

    fn with_entry(mut self, label: SharedString, action: Box<dyn Action>) -> Self {
        self.entries.push((label, action));
        self
    }

    fn build(self) -> Menu {
        Menu {
            entries: self.entries,
        }
    }
}

impl Menu {
    pub fn builder() -> MenuBuilder {
        MenuBuilder::new()
    }
}

impl MenuBar {
    pub fn new() -> Self {
        Self { menus: Vec::new() }
    }

    pub fn add_menu(&mut self, label: SharedString, menu: Menu) {
        self.menus.push((label, menu));
    }
}

impl Render for MenuBar {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let mut container = div().flex().flex_row().items_baseline().justify_start();

        for (label, menu_model) in self.menus.iter().clone() {
            let label = label.clone();
            let menu_model = menu_model.clone(); // Owned `'static` data

            container = container.child(Button::new(label.clone()).label(label).dropdown_menu(
                move |mut menu, _window, _cx| {
                    for (entry_label, action) in &menu_model.entries {
                        menu = menu.menu(entry_label.clone(), action.boxed_clone());
                    }
                    menu
                },
            ));
        }
        container
    }
}
