#[macro_export]
macro_rules! split_fields {
    ($items:expr, $ty:ty, $($field:ident),+ $(,)?) => {
        (
            $(
                {
                    let items: &[$ty] = $items;
                    items.iter()
                        .map(|item| item.$field.clone())
                        .collect::<Vec<_>>()
                },
            )+
        )
    };
}
