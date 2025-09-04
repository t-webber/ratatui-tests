#[derive(Default, Clone, Copy)]
pub enum Screen {
    #[default]
    Summary,
    Editing(EditorField),
    Exit,
}

impl Screen {
    pub fn enter_editor(&mut self) {
        *self = Screen::Editing(EditorField::default())
    }

    pub fn leave_editor(&mut self) {
        *self = Screen::Summary
    }

    pub fn exit(&mut self) {
        *self = Screen::Exit
    }

    fn try_as_field_mut(&mut self) -> Result<&mut EditorField, ()> {
        match self {
            Self::Editing(field) => Ok(field),
            _ => Err(()),
        }
    }

    pub fn clear_editor(&mut self) -> Result<(), ()> {
        self.try_as_field_mut()?.clear();
        Ok(())
    }

    pub fn switch_field(&mut self) -> Result<(), ()> {
        self.try_as_field_mut()?.switch();
        Ok(())
    }
}

#[derive(Default, Clone, Copy)]
pub enum EditorField {
    #[default]
    Key,
    Value,
}

impl EditorField {
    pub fn clear(&mut self) {
        *self = Self::default()
    }

    pub fn switch(&mut self) {
        *self = match self {
            Self::Key => Self::Value,
            Self::Value => Self::Key,
        }
    }
}
