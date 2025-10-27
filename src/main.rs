use bevy::prelude::*;

fn main() {
    App::new()
        .add_plugins((DefaultPlugins, BlendShapesPlugin))
        .run();
}

pub struct BlendShapesPlugin;

impl Plugin for BlendShapesPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup_blend_shape_demo)
            .add_systems(
                Update,
                (
                    set_morph_entities,
                    control_blend_shapes,
                    cycle_blend_shapes,
                    update_ui_text,
                ),
            );
    }
}

#[derive(Component)]
struct BlendShapeController {
    current_weight: f32,
    target_index: usize,          // Which blend shape to control
    morph_entity: Option<Entity>, // Store reference to the entity with MorphWeights
}

#[derive(Component)]
struct BlendShapeUI;

fn setup_blend_shape_demo(mut commands: Commands, asset_server: Res<AssetServer>) {
    // Spawn your character model (replace with your actual model path)
    commands.spawn((
        SceneRoot(asset_server.load("models/zophrac/zophrac.gltf#Scene0")),
        Transform::from_xyz(0.0, 0.0, 0.0),
        BlendShapeController {
            current_weight: 0.0,
            target_index: 0, // First blend shape
            morph_entity: None,
        },
    ));

    // Camera - position it better to see the model
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(0.0, 0.0, 5.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    // Add multiple lights for better visibility
    commands.spawn((
        DirectionalLight {
            shadows_enabled: true,
            illuminance: 5000.0,
            ..default()
        },
        Transform::from_rotation(Quat::from_euler(EulerRot::XYZ, -0.5, 0.5, 0.0)),
    ));

    // Add ambient light
    commands.insert_resource(AmbientLight {
        color: Color::WHITE,
        brightness: 500.0,
        affects_lightmapped_meshes: true,
    });

    // UI Text
    commands.spawn((
        Text::new("Loading model...\nUse Left/Right arrows to control blend shapes\nUse Up/Down arrows to cycle between blend shapes"),
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(10.0),
            left: Val::Px(10.0),
            ..default()
        },
        TextColor(Color::WHITE),
        BlendShapeUI,
    ));
}

fn set_morph_entities(
    mut controllers: Query<&mut BlendShapeController>,
    morph_weights_query: Query<Entity, With<MorphWeights>>,
) {
    for mut controller in controllers.iter_mut() {
        if controller.morph_entity.is_none() {
            // Try to find an entity with MorphWeights
            for entity in morph_weights_query.iter() {
                controller.morph_entity = Some(entity);
                break;
            }
        }
    }
}

fn control_blend_shapes(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut controllers: Query<&mut BlendShapeController>,
    mut morph_weights_query: Query<&mut MorphWeights>,
    time: Res<Time>,
) {
    for mut controller in controllers.iter_mut() {
        if let Some(morph_entity) = controller.morph_entity {
            if let Ok(mut morph_weights) = morph_weights_query.get_mut(morph_entity) {
                let mut weight_change = 0.0;

                // Control with arrow keys
                if keyboard_input.pressed(KeyCode::ArrowLeft) {
                    weight_change = -2.0 * time.delta_secs(); // Increased speed
                }
                if keyboard_input.pressed(KeyCode::ArrowRight) {
                    weight_change = 2.0 * time.delta_secs(); // Increased speed
                }

                // Update weight (clamped between 0.0 and 1.0)
                controller.current_weight =
                    (controller.current_weight + weight_change).clamp(0.0, 1.0);

                // Apply to the specific blend shape
                if controller.target_index < morph_weights.weights().len() {
                    morph_weights.weights_mut()[controller.target_index] =
                        controller.current_weight;
                }
            }
        }
    }
}

fn cycle_blend_shapes(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut controllers: Query<&mut BlendShapeController>,
    morph_weights_query: Query<&MorphWeights>,
) {
    if keyboard_input.just_pressed(KeyCode::ArrowUp)
        || keyboard_input.just_pressed(KeyCode::ArrowDown)
    {
        for mut controller in controllers.iter_mut() {
            if let Some(morph_entity) = controller.morph_entity {
                if let Ok(morph_weights) = morph_weights_query.get(morph_entity) {
                    let max_index = morph_weights.weights().len().saturating_sub(1);

                    if keyboard_input.just_pressed(KeyCode::ArrowUp) {
                        controller.target_index = (controller.target_index + 1).min(max_index);
                    } else {
                        controller.target_index = controller.target_index.saturating_sub(1);
                    }

                    // Reset weight when changing blend shape
                    controller.current_weight = 0.0;
                }
            }
        }
    }
}

fn update_ui_text(
    controllers: Query<&BlendShapeController>,
    mut ui_text: Query<&mut Text, With<BlendShapeUI>>,
    morph_weights_query: Query<&MorphWeights>,
) {
    if let Ok(controller) = controllers.single() {
        if let Ok(mut text) = ui_text.single_mut() {
            if let Some(morph_entity) = controller.morph_entity {
                if let Ok(morph_weights) = morph_weights_query.get(morph_entity) {
                    let percentage = (controller.current_weight * 100.0).round();
                    let total_blend_shapes = morph_weights.weights().len();
                    **text = format!(
                        "Blend Shape Weight: {:.0}%\nTarget Index: {} / {}\nUse Left/Right arrows to control weight\nUse Up/Down arrows to cycle blend shapes",
                        percentage,
                        controller.target_index,
                        total_blend_shapes.saturating_sub(1)
                    );
                } else {
                    **text = "MorphWeights entity found but can't access it".to_string();
                }
            } else {
                **text = "Searching for morph targets...".to_string();
            }
        }
    }
}
