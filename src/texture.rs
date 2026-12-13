use glam::Vec3;
use image::{ImageResult, RgbImage};

pub struct Texture {
    pub pixels: RgbImage,
}

impl Texture {
    pub fn load(path: &str) -> ImageResult<Self> {
        let pixels = image::open(path)?.to_rgb8();
        Ok(Self { pixels })
    }

    pub fn sample(&self, u: f32, v: f32) -> Vec3 {
        let width = self.pixels.width();
        let height = self.pixels.height();
        let x = (u * width as f32).floor() as u32 % width; // wraps around in case u = 1
        let y = ((v * height as f32).floor() as u32).min(height - 1); // takes min in case v = 1
        let pixel = self.pixels.get_pixel(x, y);
        Vec3::new(pixel[0] as f32, pixel[1] as f32, pixel[2] as f32) / 255.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgb;

    #[test]
    fn samples_rows_and_columns() {
        let mut pixels = RgbImage::new(2, 2);
        pixels.put_pixel(0, 0, Rgb([255, 0, 0]));
        pixels.put_pixel(1, 0, Rgb([0, 255, 0]));
        pixels.put_pixel(0, 1, Rgb([0, 0, 255]));
        pixels.put_pixel(1, 1, Rgb([255, 255, 255]));
        let texture = Texture { pixels };
        assert_eq!(texture.sample(0.25, 0.25), Vec3::X);
        assert_eq!(texture.sample(0.75, 0.25), Vec3::Y);
        assert_eq!(texture.sample(0.25, 0.75), Vec3::Z);
        assert_eq!(texture.sample(0.75, 0.75), Vec3::ONE);
        assert_eq!(texture.sample(0.25, 1.0), Vec3::Z);
        assert_eq!(texture.sample(1.0, 0.25), Vec3::X);
    }

    #[test]
    fn loads_earth_jpeg() {
        let texture = Texture::load("assets/stage4/earth-map.jpg").unwrap();
        assert_eq!(texture.pixels.width(), 1024);
        assert_eq!(texture.pixels.height(), 512);
    }
}
