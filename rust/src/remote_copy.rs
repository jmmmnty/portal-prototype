use godot::prelude::*;
use godot::classes::{ StaticBody2D };
use crate::{ball::Ball};
use crate::player_ball::PlayerBall;

pub enum Orig {
    None,
    Ball( Gd<Ball>),
    Player( Gd<PlayerBall> ),
}

impl Default for Orig {
    fn default() -> Self { Orig::None }
}

#[derive(GodotClass)]
#[class(init,base=StaticBody2D)]
pub struct RemoteCopy {
    pub original2 : Orig,

    base: Base<StaticBody2D>
}

