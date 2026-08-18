use bevy::prelude::*;
use bevy::render::settings::*;
use bevy::render::RenderPlugin;
use bevy::text::FontSize;

mod wfc;
use wfc::*;

#[derive(Component)]
struct Sprites(Vec<Sprite>);

#[derive(Component)]
struct Grid(Vec<Tile>);

#[derive(Component)]
struct RectangleIndexes {
    grid_ind: usize,
    // Kept for parity with the original click handler / debugging.
    #[allow(dead_code)]
    i: usize,
    #[allow(dead_code)]
    j: usize,
}

/// Marker for grid cell meshes (despawned on restart).
#[derive(Component)]
struct GridCell;

/// Marker for collapsed tile sprites (despawned on restart).
#[derive(Component)]
struct TileSprite;

const SPRITE_SIZE: f32 = 50.;
const SPRITE_GAP: f32 = 10.0;
const GREEN: Color = Color::srgb(0., 0.2, 0.);

fn main() {
    App::new()
        .add_plugins((
            DefaultPlugins.set(RenderPlugin {
                render_creation: WgpuSettings {
                    backends: Some(Backends::VULKAN),
                    ..default()
                }
                .into(),
                ..default()
            }),
            MeshPickingPlugin,
        ))
        .add_systems(Startup, setup)
        .add_systems(Update, button_system)
        .run();
}

fn setup(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    meshes: ResMut<Assets<Mesh>>,
    materials: ResMut<Assets<ColorMaterial>>,
) {
    commands.spawn(Camera2d);

    // Text with one section
    commands.spawn((
        // Accepts a `String` or any type that converts into a `String`, such as `&str`
        Text::new("Plz click on some rect"),
        TextFont {
            // This font is loaded and will be used instead of the default font.
            // font: asset_server.load("fonts/FiraSans-Bold.ttf"),
            font_size: FontSize::Px(32.0),
            ..default()
        },
        // Set the justification of the Text
        TextLayout::justify(Justify::Right),
        // Set the style of the Node itself.
        Node {
            justify_self: JustifySelf::Center,
            ..default()
        },
        Label,
    ));

    commands
        .spawn((
            Button,
            Node {
                top: Val::Px(60.0),
                border: UiRect::all(Val::Px(5.0)),
                justify_self: JustifySelf::Center,
                border_radius: BorderRadius::all(Val::Px(40.)),
                ..default()
            },
            BorderColor::all(Color::BLACK),
        ))
        .with_children(|builder| {
            builder.spawn((
                Text::new("Restart"),
                TextFont {
                    font_size: FontSize::Px(32.0),
                    ..default()
                },
                TextColor(Color::srgb(0.9, 0.9, 0.9)),
            ));
        });

    let mut sprites: Vec<Sprite> = vec![];

    let mut sprite_0: Sprite = Sprite::from_image(asset_server.load("blank.png"));
    sprite_0.custom_size = Some(Vec2::new(SPRITE_SIZE, SPRITE_SIZE));
    sprites.push(sprite_0);

    let mut sprite_1: Sprite = Sprite::from_image(asset_server.load("down.png"));
    sprite_1.custom_size = Some(Vec2::new(SPRITE_SIZE, SPRITE_SIZE));
    sprites.push(sprite_1);

    let mut sprite_2: Sprite = Sprite::from_image(asset_server.load("left.png"));
    sprite_2.custom_size = Some(Vec2::new(SPRITE_SIZE, SPRITE_SIZE));
    sprites.push(sprite_2);

    let mut sprite_3: Sprite = Sprite::from_image(asset_server.load("right.png"));
    sprite_3.custom_size = Some(Vec2::new(SPRITE_SIZE, SPRITE_SIZE));
    sprites.push(sprite_3);

    let mut sprite_4: Sprite = Sprite::from_image(asset_server.load("up.png"));
    sprite_4.custom_size = Some(Vec2::new(SPRITE_SIZE, SPRITE_SIZE));
    sprites.push(sprite_4);

    commands.spawn(Sprites(sprites));

    make_grid(commands, meshes, materials);
}

fn make_grid(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    let mut grid: Vec<Tile> = new_grid();
    let mut half_of_matrix_len: f32 =
        ((DIM as f32) * SPRITE_SIZE + ((DIM - 1) as f32) * SPRITE_GAP) / 2.0;
    half_of_matrix_len -= SPRITE_SIZE / 2.0;
    let mut x_start: f32 = 0.0 - half_of_matrix_len;
    let mut y_start: f32 = 0.0 + half_of_matrix_len;
    for i in 0..DIM {
        for j in 0..DIM {
            let grid_ind: usize = i * DIM + j;
            commands
                .spawn((
                    Mesh2d(meshes.add(Rectangle::new(SPRITE_SIZE, SPRITE_SIZE))),
                    MeshMaterial2d(materials.add(GREEN)),
                    Transform::from_xyz(x_start, y_start, 0.0),
                    RectangleIndexes { grid_ind, i, j },
                    GridCell,
                ))
                .observe(on_rect_click);

            // can_be_collapsed already true from new_grid(); keep field in sync with spawn
            grid[grid_ind].can_be_collapsed = true;

            x_start += SPRITE_SIZE + SPRITE_GAP;
        }
        x_start = 0.0 - half_of_matrix_len;
        y_start -= SPRITE_SIZE + SPRITE_GAP;
    }

    commands.spawn(Grid(grid));
}

#[allow(clippy::too_many_arguments)]
fn on_rect_click(
    click: On<Pointer<Click>>,
    mut transforms: Query<&mut Transform>,
    mut rect_indexes_q: Query<&RectangleIndexes>,
    mut commands: Commands,
    spites_q: Query<&Sprites>,
    mut grid_q: Query<&mut Grid>,
    mut mat_query: Query<
        (&mut MeshMaterial2d<ColorMaterial>, &RectangleIndexes),
        With<RectangleIndexes>,
    >,
    mut materials: ResMut<Assets<ColorMaterial>>,
    mut text_query: Query<&mut Text, With<Label>>,
) {
    let mut text: Mut<'_, Text> = text_query.single_mut().unwrap();

    println!("click on rect happened");

    let rect_indexes: &RectangleIndexes = rect_indexes_q.get_mut(click.entity).unwrap();
    let grid: &mut Vec<Tile> = &mut grid_q.single_mut().unwrap().0;

    if grid[rect_indexes.grid_ind].can_be_collapsed {
        if let Ok(transform) = transforms.get_mut(click.entity) {
            shuffle_tile_options(&mut grid[rect_indexes.grid_ind]);

            match try_collapse_cell(grid, rect_indexes.grid_ind) {
                Ok(tile_opt) => {
                    commands.entity(click.entity).remove::<Mesh2d>();
                    let spr_struct = spites_q.single();
                    let tile_option_index = match tile_opt {
                        TileOption::Blank => 0,
                        TileOption::Down => 1,
                        TileOption::Left => 2,
                        TileOption::Right => 3,
                        TileOption::Up => 4,
                    };
                    let sprite: &Sprite = &spr_struct.unwrap().0[tile_option_index];
                    commands.spawn((
                        sprite.clone(),
                        Transform::from_xyz(transform.translation.x, transform.translation.y, 0.),
                        TileSprite,
                    ));

                    println!("rect_index, {:?}", rect_indexes.grid_ind);

                    if !all_cell_collapsed(grid) {
                        println!("grid after update_near_cells_TileOptions {:?}", grid);

                        match find_and_mark_random_tile_with_low_entropy(grid) {
                            Ok(indexes_2_collapse) => {
                                for elem in mat_query.iter_mut() {
                                    let some_mut: Mut<'_, MeshMaterial2d<ColorMaterial>> = elem.0;
                                    let asset_id: AssetId<ColorMaterial> = some_mut.0.id();
                                    if indexes_2_collapse.contains(&elem.1.grid_ind) {
                                        materials.get_mut(asset_id).unwrap().color = GREEN;
                                    } else {
                                        materials.get_mut(asset_id).unwrap().color = Color::BLACK;
                                    }
                                }
                                text.0 = String::from("Ok, this cell is collapsed");
                            }
                            Err(_) => {
                                text.0 = String::from(
                                    "Contradiction: no cell left to collapse, press Restart",
                                );
                            }
                        }
                    } else {
                        text.0 = String::from("All cells are collapsed, game over");
                    }

                    println!("grid after click {:?}", grid);
                }
                Err(_) => {
                    text.0 = String::from(
                        "Contradiction for this cell, try another green one or Restart",
                    );
                }
            }
        } else {
            println!("Can't get transform");
        }
    } else {
        text.0 = String::from("Can't collapse this cell yet, plz click on green");
    }
}

#[allow(clippy::too_many_arguments)]
fn button_system(
    mut interaction_query: Query<&Interaction, (Changed<Interaction>, With<Button>)>,
    mut commands: Commands,
    cell_query: Query<Entity, With<GridCell>>,
    tile_sprite_query: Query<Entity, With<TileSprite>>,
    mut text_query: Query<&mut Text, With<Label>>,
    grid_query: Query<Entity, With<Grid>>,
    meshes: ResMut<Assets<Mesh>>,
    materials: ResMut<Assets<ColorMaterial>>,
) {
    for interaction in &mut interaction_query {
        if *interaction == Interaction::Pressed {
            println!("Btn is pressed");

            for entity in cell_query.iter() {
                commands.entity(entity).despawn();
            }
            for entity in tile_sprite_query.iter() {
                commands.entity(entity).despawn();
            }
            for entity in grid_query.iter() {
                commands.entity(entity).despawn();
            }

            text_query.single_mut().unwrap().0 = String::from("Plz click on some rect");

            println!("materials: {:?}", materials.len());

            make_grid(commands, meshes, materials);
            break;
        }
    }
}
