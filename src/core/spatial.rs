use regex::Regex;
use std::sync::OnceLock;

#[derive(Debug, Clone, Copy)]
pub struct Position {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

#[derive(Debug, Clone, Copy)]
pub struct Quaternion {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub w: f64,
}

#[derive(Debug, Clone, Copy)]
pub struct SpatialData {
    pub position: Position,
    pub rotation: Option<Quaternion>, 
}

/// Extracts spatial data (coordinates and optional rotation) from a screenshot filename.
///
/// Tarkov screenshots often include coordinates in the filename:
/// `..._X, Y, Z_...` or `..._X, Y, Z_QX, QY, QZ, QW_...`
///
/// # Arguments
/// * `filename` - The name of the screenshot file.
///
/// # Returns
/// * `Option<SpatialData>` - The parsed position and rotation, if found.
pub fn parse_screenshot_filename(filename: &str) -> Option<SpatialData> {
    static POS_REGEX: OnceLock<Regex> = OnceLock::new();
    let re = POS_REGEX.get_or_init(|| {
        // Regex matches: X, Y, Z followed optionally by _QX, QY, QZ, QW
        // Values can be negative and have decimals.
        // The rotation part is non-capturing group (?:...) containing capturing groups.
        Regex::new(r"(?P<x>-?[\d]+\.[\d]{2}), (?P<y>-?[\d]+\.[\d]{2}), (?P<z>-?[\d]+\.[\d]{2})(?:_(?P<rx>-?[\d]+\.[\d]+), (?P<ry>-?[\d]+\.[\d]+), (?P<rz>-?[\d]+\.[\d]+), (?P<rw>-?[\d]+\.[\d]+))?")
            .expect("Invalid Spatial Regex")
    });

    let caps = re.captures(filename)?;
    
    let x = caps.name("x")?.as_str().parse().ok()?;
    let y = caps.name("y")?.as_str().parse().ok()?;
    let z = caps.name("z")?.as_str().parse().ok()?;

    let rotation = if let (Some(rx), Some(ry), Some(rz), Some(rw)) = (caps.name("rx"), caps.name("ry"), caps.name("rz"), caps.name("rw")) {
         Some(Quaternion {
             x: rx.as_str().parse().ok()?,
             y: ry.as_str().parse().ok()?,
             z: rz.as_str().parse().ok()?,
             w: rw.as_str().parse().ok()?,
         })
    } else {
        None
    };

    Some(SpatialData {
        position: Position { x, y, z },
        rotation
    })
}

/// Calculates the yaw (heading) in degrees from a Quaternion.
///
/// Formula: `yaw = atan2(2.0*(rw*ry + rx*rz), 1.0 - 2.0*(rx*rx + ry*ry))`
/// This converts the 3D rotation into a 2D map heading.
pub fn calculate_yaw(q: Quaternion) -> f64 {
    let sin_y_cosp = 2.0 * (q.w * q.y + q.x * q.z);
    let cos_y_cosp = 1.0 - 2.0 * (q.x * q.x + q.y * q.y);
    
    // atan2 returns radians
    let yaw_rad = sin_y_cosp.atan2(cos_y_cosp);
    
    // Convert to degrees for UI rotation
    yaw_rad.to_degrees()
}
