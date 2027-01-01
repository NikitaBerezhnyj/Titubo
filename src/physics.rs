use crate::creature::{BONE_RADIUS, HEAD_RADIUS, Invalid, Skeleton};
use crate::track::Ground;
use rapier2d::prelude::*;

/// Seconds per physics step.
pub const DT: f32 = 1.0 / 60.0;
/// How far a joint turns either way from the angle it was drawn at, in radians.
pub const JOINT_LIMIT: f32 = 1.0;
/// Radians per second.
pub const MUSCLE_SPEED: f32 = 6.0;

/// Speed asked of a muscle per radian of error, per second.
const MUSCLE_GAIN: f32 = 12.0;
/// Every muscle can hold the whole creature at this distance, in meters.
const MUSCLE_LEVER: f32 = 0.5;
const HEAD_DENSITY: f32 = 40.0;
const BONE_DENSITY: f32 = 100.0;
const FRICTION: f32 = 1.0;
const SOLVER_ITERATIONS: usize = 8;
/// With fewer, a creature standing still creeps along as one of its feet keeps hopping.
const PGS_ITERATIONS: usize = 8;
const TOUCH_MARGIN: f32 = 0.02;
/// The ground stays flat this far past its ends.
const BEYOND: f32 = 1000.0;

const GROUND: Group = Group::GROUP_1;
const CREATURE: Group = Group::GROUP_2;

struct Part {
    body: RigidBodyHandle,
    joint: ImpulseJointHandle,
    parent: RigidBodyHandle,
    /// The far end of the bone, relative to its joint.
    end: Vector,
}

/// One creature alone in its own world.
pub struct Simulation {
    world: PhysicsWorld,
    head: RigidBodyHandle,
    parts: Vec<Part>,
    ground: Vec<Vector>,
    /// The torque cap of every muscle, also used as its torque per radian per second of error.
    strength: f32,
}

impl Simulation {
    /// Puts the creature on the flat ground just before the start, in the pose it was drawn.
    pub fn new(skeleton: &Skeleton, ground: &Ground) -> Result<Self, Invalid> {
        skeleton.validate()?;
        let mut world = PhysicsWorld::new();
        world.integration_parameters.dt = DT;
        world.integration_parameters.num_solver_iterations = SOLVER_ITERATIONS;
        world.integration_parameters.num_internal_pgs_iterations = PGS_ITERATIONS;

        let mut points: Vec<Vector> = ground.points().iter().map(|&p| p.into()).collect();
        points[0].x -= BEYOND;
        points.last_mut().expect("ground has points").x += BEYOND;
        world.insert(
            RigidBodyBuilder::fixed(),
            ColliderBuilder::polyline(points.clone(), None)
                .friction(FRICTION)
                .collision_groups(groups(GROUND, CREATURE)),
        );

        let origin = spawn(skeleton, ground);
        let (head, _) = world.insert(
            body(origin),
            part_collider(ColliderBuilder::ball(HEAD_RADIUS), HEAD_DENSITY),
        );
        let mut simulation = Self {
            world,
            head,
            parts: Vec::new(),
            ground: points,
            strength: 0.0,
        };
        for index in 0..skeleton.bones.len() {
            simulation.attach(skeleton, index, origin);
        }

        let mass: f32 = simulation
            .world
            .bodies
            .iter()
            .filter(|(_, body)| body.is_dynamic())
            .map(|(_, body)| body.mass())
            .sum();
        simulation.strength = mass * 9.81 * MUSCLE_LEVER;
        for (_, joint) in simulation.world.impulse_joints.iter_mut() {
            joint
                .data
                // The default acceleration based model is far too weak between two light bones.
                .set_motor_model(JointAxis::AngX, MotorModel::ForceBased)
                .set_motor_max_force(JointAxis::AngX, simulation.strength)
                .set_motor_velocity(JointAxis::AngX, 0.0, simulation.strength);
        }
        Ok(simulation)
    }

    fn attach(&mut self, skeleton: &Skeleton, index: usize, origin: Vector) {
        let bone = skeleton.bones[index];
        let start = Vector::from(skeleton.start(index));
        let end = Vector::from(bone.end) - start;
        let (parent, anchor) = match bone.parent {
            Some(parent) => (self.parts[parent].body, self.parts[parent].end),
            None => (self.head, Vector::ZERO),
        };
        let (child, _) = self.world.insert(
            body(origin + start),
            part_collider(
                ColliderBuilder::capsule_from_endpoints(Vector::ZERO, end, BONE_RADIUS),
                BONE_DENSITY,
            ),
        );
        let joint = self.world.impulse_joints.insert(
            parent,
            child,
            RevoluteJointBuilder::new()
                .local_anchor1(anchor)
                .local_anchor2(Vector::ZERO)
                .limits([-JOINT_LIMIT, JOINT_LIMIT])
                .contacts_enabled(false),
            true,
        );
        self.parts.push(Part {
            body: child,
            joint,
            parent,
            end,
        });
    }

    /// Advances one step of `DT`, each muscle turning its joint toward its target angle.
    /// There is one target per bone, in radians from the drawn pose.
    pub fn step(&mut self, targets: &[f32]) {
        debug_assert_eq!(targets.len(), self.parts.len());
        for (index, &target) in targets.iter().enumerate().take(self.parts.len()) {
            let error = target.clamp(-JOINT_LIMIT, JOINT_LIMIT) - self.angle(index);
            let speed = (error * MUSCLE_GAIN).clamp(-MUSCLE_SPEED, MUSCLE_SPEED);
            if let Some(joint) = self
                .world
                .impulse_joints
                .get_mut(self.parts[index].joint, true)
            {
                joint
                    .data
                    .set_motor_velocity(JointAxis::AngX, speed, self.strength);
            }
        }
        self.world.step();
    }

    pub fn head(&self) -> [f32; 2] {
        self.world.bodies[self.head].translation().into()
    }

    /// The head's rotation from the drawn pose, in radians, counterclockwise.
    pub fn tilt(&self) -> f32 {
        self.world.bodies[self.head].rotation().angle()
    }

    /// The joint angle of a bone from the drawn pose.
    pub fn angle(&self, bone: usize) -> f32 {
        let part = &self.parts[bone];
        let parent = self.world.bodies[part.parent].rotation().angle();
        let child = self.world.bodies[part.body].rotation().angle();
        let turn = child - parent;
        turn.sin().atan2(turn.cos())
    }

    pub fn bones(&self) -> usize {
        self.parts.len()
    }

    /// Where a bone is now: its joint and its far end.
    pub fn bone(&self, bone: usize) -> [[f32; 2]; 2] {
        let part = &self.parts[bone];
        let pose = self.world.bodies[part.body].position();
        [pose.translation.into(), (*pose * part.end).into()]
    }

    /// Where points given relative to the joint of a bone, as drawn, are now.
    pub fn place<'a>(
        &'a self,
        bone: usize,
        points: &'a [[f32; 2]],
    ) -> impl Iterator<Item = [f32; 2]> + 'a {
        let pose = self.world.bodies[self.parts[bone].body].position();
        points
            .iter()
            .map(move |&point| (*pose * Vector::from(point)).into())
    }

    pub fn head_touches_ground(&self) -> bool {
        self.touches(self.head().into(), HEAD_RADIUS)
    }

    /// Whether the far end of a bone is on the ground.
    pub fn touches_ground(&self, bone: usize) -> bool {
        self.touches(self.bone(bone)[1].into(), BONE_RADIUS)
    }

    /// Whether the physics broke down and rapier froze a part of the world.
    pub fn exploded(&self) -> bool {
        !self.world.quarantine().is_empty()
    }

    fn touches(&self, center: Vector, radius: f32) -> bool {
        let reach = radius + TOUCH_MARGIN;
        self.ground.windows(2).any(|pair| {
            let [a, b] = [pair[0], pair[1]];
            if center.x < a.x - reach || center.x > b.x + reach {
                return false;
            }
            let along = b - a;
            let t = ((center - a).dot(along) / along.length_squared()).clamp(0.0, 1.0);
            center.distance(a + along * t) <= reach
        })
    }
}

/// The head position that keeps every part above the apron and behind the start line.
fn spawn(skeleton: &Skeleton, ground: &Ground) -> Vector {
    let mut right = HEAD_RADIUS;
    let mut bottom = -HEAD_RADIUS;
    for bone in &skeleton.bones {
        right = right.max(bone.end[0] + BONE_RADIUS);
        bottom = bottom.min(bone.end[1] - BONE_RADIUS);
    }
    Vector::new(-right, ground.height_at(-right) - bottom + 0.01)
}

fn body(at: Vector) -> RigidBodyBuilder {
    // A sleeping creature would ignore its muscles.
    RigidBodyBuilder::dynamic()
        .translation(at)
        .can_sleep(false)
        .ccd_enabled(true)
}

fn part_collider(shape: ColliderBuilder, density: f32) -> ColliderBuilder {
    shape
        .density(density)
        .friction(FRICTION)
        .collision_groups(groups(CREATURE, GROUND))
}

fn groups(memberships: Group, filter: Group) -> InteractionGroups {
    InteractionGroups::new(memberships, filter, InteractionTestMode::And)
}
