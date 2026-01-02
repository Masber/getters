#[derive(Debug)]
pub struct MyStruct {
    name: Option<String>,
    images: Option<Vec<MyImage>>,
}

#[derive(Debug)]
pub struct MyImage {
    id: Option<String>,
}

impl MyStruct {
    pub fn image_ids(&self) -> impl Iterator<Item = &str> {
        self.images
            .iter()
            .flatten()
            .filter_map(|image| image.id.as_deref())
    }
}

pub fn main() {
    let image_1 = MyImage {
        id: Some("1".to_string()),
    };
    let image_2 = MyImage {
        id: Some("2".to_string()),
    };

    let mut my_images = Vec::new();
    my_images.push(image_1);
    my_images.push(image_2);

    let my_struct = MyStruct {
        name: Some("my_struct".to_string()),
        images: Some(my_images),
    };

    println!("{:#?}", my_struct);

    println!("{:?}", my_struct.image_ids().collect::<Vec<_>>());
}
