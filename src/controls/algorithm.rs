use std::f64::INFINITY;

use crate::shared::types::{DriveCommand, Point2, VehicleSpec, VehicleState};

pub struct Controller {
    pub vehicle: VehicleSpec,
}

impl Controller {
    /// `vehicle` has the wheelbase and the speed and steering limits.
    pub fn new(vehicle: VehicleSpec) -> Self {
        Self { vehicle }
    }

    /// Speed and steering to follow `path`. Positive steering is a left turn.
    /// The numbers you return already have to sit inside the car's speed and steering caps.
    /// The node publishes them unchanged. `dt_s` is the time since the last call, in seconds.
    /// This starter always stops. See Controls in `docs/project.md`.
    pub fn command(&mut self, state: &VehicleState, path: &[Point2], _dt_s: f64) -> DriveCommand {
        // Edit me...
        //need to get the angle between two world points and then put this into drive command
        if path.is_empty(){
            return DriveCommand::STOP
        }
        let current = state.pose.position;
        let mut closest_index = 0;
        for i in 0..path.len(){
            if current.distance(path[i]) < current.distance(path[closest_index]) {
                closest_index = i;
            }
        }

        let mut target = path[path.len()-1];
        let lookahead = 0.4;

        if closest_index == path.len() - 1 || path.len() == 1{
            target = path[path.len()-1];
        } else {
            let mut segment_length = path[closest_index].distance(path[closest_index+1]);
            if segment_length < lookahead{
                let mut remaining = 0.4;
                while closest_index < path.len()-1{
                    segment_length = path[closest_index].distance(path[closest_index+1]);
                    if segment_length < remaining{
                        remaining -= segment_length;
                    }
                    else{
                        let x = path[closest_index].x + (path[closest_index + 1].x - path[closest_index].x) * remaining/segment_length;
                        let y = path[closest_index].y + (path[closest_index + 1].y - path[closest_index].y) * remaining/segment_length;
                        target = Point2{x: x, y: y};
                        break;
                    }
                    closest_index += 1
                }
            } else {
                let x = path[closest_index].x + (path[closest_index + 1].x - path[closest_index].x) * lookahead/segment_length;
                let y = path[closest_index].y + (path[closest_index + 1].y - path[closest_index].y) * lookahead/segment_length;
                target = Point2{x: x, y: y};
            }
        }
        
        let transformed_target = state.pose.inverse_transform(target);
        let d = (transformed_target.distance(Point2 { x: 0.0, y: 0.0})).powi(2);
        if d<= 0.0{
            return DriveCommand::STOP
        }
        let curvature = (2.0 * transformed_target.y) / d;
        let theta = (&self.vehicle.wheelbase_m * curvature).atan().clamp(-1.0 * *&self.vehicle.max_steering_rad, *&self.vehicle.max_steering_rad);
        let speed = if theta.abs() > 0.8 * self.vehicle.max_steering_rad {
            self.vehicle.max_speed_mps * 0.2
        } else {
            self.vehicle.max_speed_mps * 0.5
        };

        DriveCommand{speed_mps: speed, steering_rad: theta}
        // ...till here.
    }
}
