#[doc(hidden)]
pub mod __private {
    pub use ::bevy_app;
    pub use ::bevy_ecs;
    pub use ::bevy_picking;
    pub use ::bevy_state;
    pub use ::paste;

    #[cfg(feature = "bevy_egui")]
    pub use ::bevy_egui;

    #[cfg(feature = "serialize")]
    pub use ::serde;
}

use __private::bevy_ecs::observer::On;
use __private::bevy_ecs::system::{Res, ResMut, SystemParam};
use __private::bevy_picking::events::PointerClick;
use __private::bevy_picking::pointer::PointerButton;
use __private::bevy_state::{prelude::*, state::FreelyMutableState};

pub trait TransitionableState: States + FreelyMutableState {
    fn next(&self) -> Self;

    fn advance(mut state: StateTransition<Self>) {
        state.next();
    }

    fn advance_on_click(click: On<PointerClick>, mut state: StateTransition<Self>) {
        if click.button == PointerButton::Primary {
            state.next();
        }
    }
}

#[derive(SystemParam)]
pub struct StateTransition<'w, T: TransitionableState> {
    state: Res<'w, State<T>>,
    next: ResMut<'w, NextState<T>>,
}

impl<'w, T: TransitionableState> StateTransition<'w, T> {
    pub fn current(&self) -> &T {
        self.state.get()
    }

    pub fn next(&mut self) {
        self.next.set(self.state.next());
    }

    pub fn set(&mut self, next: T) {
        self.next.set(next);
    }
}

pub fn next_state<T: TransitionableState>(mut state: crate::StateTransition<T>) {
    state.next();
}

#[doc(hidden)]
#[macro_export]
macro_rules! __impl_state_transitions {
    ($state:ty;) => {};

    (
        $state:ty;
        transitions { $( $from:ident => $to:ident ),* $(,)? }
        fallback => $fallback:ident
    ) => {
        impl $crate::TransitionableState for $state {
            fn next(&self) -> Self {
                match self {
                    $( Self::$from => Self::$to, )*
                    _ => Self::$fallback,
                }
            }
        }
    };

    (
        $state:ty;
        transitions { $( $from:ident => $to:ident ),* $(,)? }
    ) => {
        impl $crate::TransitionableState for $state {
            fn next(&self) -> Self {
                match self {
                    $( Self::$from => Self::$to, )*
                    _ => self.clone(),
                }
            }
        }
    };

    (
        $state:ty;
        fallback => $fallback:ident
    ) => {
        impl $crate::TransitionableState for $state {
            fn next(&self) -> Self {
                Self::$fallback
            }
        }
    };
}

#[macro_export]
macro_rules! state {
    // Transitions + fallback
    (
        $base:ident => { $( $state:ident ),* $(,)? }
        transitions { $( $from:ident => $to:ident ),* $(,)? }
        fallback => $fallback:ident
    ) => {
        $crate::__state_enum!($base { $( $state ),* });

        $crate::__private::paste::paste! {
            impl $crate::TransitionableState for [<$base State>] {
                fn next(&self) -> Self {
                    match self {
                        $( Self::$from => Self::$to, )*
                        _ => Self::$fallback,
                    }
                }
            }
        }

        $crate::__impl_state_app_ext! {
            $base {
                $( $state ),*
            }
        }
    };

    // Transitions only
    (
        $base:ident => { $( $state:ident ),* $(,)? }
        transitions { $( $from:ident => $to:ident ),* $(,)? }
    ) => {
        $crate::__state_enum!($base { $( $state ),* });

        $crate::__private::paste::paste! {
            impl $crate::TransitionableState for [<$base State>] {
                fn next(&self) -> Self {
                    match self {
                        $( Self::$from => Self::$to, )*
                        _ => self.clone(),
                    }
                }
            }
        }

        $crate::__impl_state_app_ext! {
            $base {
                $( $state ),*
            }
        }
    };

    // Fallback only
    (
        $base:ident => { $( $state:ident ),* $(,)? }
        fallback => $fallback:ident
    ) => {
        $crate::__state_enum!($base { $( $state ),* });

        $crate::__private::paste::paste! {
            impl $crate::TransitionableState for [<$base State>] {
                fn next(&self) -> Self {
                    Self::$fallback
                }
            }
        }

        $crate::__impl_state_app_ext! {
            $base {
                $( $state ),*
            }
        }
    };

    // Neither
    (
        $base:ident => { $( $state:ident ),* $(,)? }
    ) => {
        $crate::__state_enum!($base { $( $state ),* });

        $crate::__impl_state_app_ext! {
            $base {
                $( $state ),*
            }
        }
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __state_enum {
    ($base:ident { $( $state:ident ),+ }) => {
        $crate::__private::paste::paste! {
            $crate::__maybe_derive_serde! {
                #[derive(
                    $crate::__private::bevy_state::prelude::States,
                    Debug, Clone, Copy, PartialEq, Eq, Hash, Default
                )]
                pub enum [<$base State>] {
                    #[default]
                    $( $state, )*
                }
            }

            pub trait [<$base StatePluginExt>] {
                fn configure(&self, _app: &mut $crate::__private::bevy_app::App) {}
            }

            pub struct [<$base StatePlugin>];
            impl $crate::__private::bevy_app::Plugin for [<$base StatePlugin>] {
                fn build(&self, app: &mut $crate::__private::bevy_app::App) {
                    use $crate::__private::bevy_state::app::AppExtStates;
                    app.init_state::<[<$base State>]>();

                    <Self as [<$base StatePluginExt>]>::configure(self, app);
                }
            }
        }
    };
}

#[macro_export]
macro_rules! sub_state {
    // Transitions + fallback
    (
        $base:ident($parent:path = $exact:path) => {
            $( $state:ident ),* $(,)?
        }
        transitions {
            $( $from:ident => $to:ident ),* $(,)?
        }
        fallback => $fallback:ident
    ) => {
        $crate::__sub_state_enum!(
            $base($parent = $exact) => { $( $state ),* }
        );

        $crate::__private::paste::paste! {
            impl $crate::TransitionableState for [<$base State>] {
                fn next(&self) -> Self {
                    match self {
                        $( Self::$from => Self::$to, )*
                        _ => Self::$fallback,
                    }
                }
            }
        }

        $crate::__impl_state_app_ext! {
            $base {
                $( $state ),*
            }
        }
    };

    // Transitions only
    (
        $base:ident($parent:path = $exact:path) => {
            $( $state:ident ),* $(,)?
        }
        transitions {
            $( $from:ident => $to:ident ),* $(,)?
        }
    ) => {
        $crate::__sub_state_enum!(
            $base($parent = $exact) => { $( $state ),* }
        );

        $crate::__private::paste::paste! {
            impl $crate::TransitionableState for [<$base State>] {
                fn next(&self) -> Self {
                    match self {
                        $( Self::$from => Self::$to, )*
                        _ => self.clone(),
                    }
                }
            }
        }

        $crate::__impl_state_app_ext! {
            $base {
                $( $state ),*
            }
        }
    };

    // Fallback only
    (
        $base:ident($parent:path = $exact:path) => {
            $( $state:ident ),* $(,)?
        }
        fallback => $fallback:ident
    ) => {
        $crate::__sub_state_enum!(
            $base($parent = $exact) => { $( $state ),* }
        );

        $crate::__private::paste::paste! {
            impl $crate::TransitionableState for [<$base State>] {
                fn next(&self) -> Self {
                    Self::$fallback
                }
            }
        }

        $crate::__impl_state_app_ext! {
            $base {
                $( $state ),*
            }
        }
    };

    // Neither
    (
        $base:ident($parent:path = $exact:path) => {
            $( $state:ident ),* $(,)?
        }
    ) => {
        $crate::__sub_state_enum!(
            $base($parent = $exact) => { $( $state ),* }
        );

        $crate::__impl_state_app_ext! {
            $base {
                $( $state ),*
            }
        }
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __sub_state_enum {
    (
        $base:ident($parent:path = $exact:path) => {
            $( $state:ident ),+ $(,)?
        }
    ) => {
        $crate::__private::paste::paste! {
            $crate::__maybe_derive_serde! {
                #[derive(
                    $crate::__private::bevy_state::prelude::SubStates,
                    Debug, Clone, Copy, PartialEq, Eq, Hash, Default
                )]
                #[source($parent = $exact)]
                pub enum [<$base State>] {
                    #[default]
                    $( $state, )*
                }
            }

            pub trait [<$base StatePluginExt>] {
                fn configure(&self, _app: &mut $crate::__private::bevy_app::App) {}
            }

            pub struct [<$base StatePlugin>];
            impl $crate::__private::bevy_app::Plugin for [<$base StatePlugin>] {
                fn build(&self, app: &mut $crate::__private::bevy_app::App) {
                    use $crate::__private::bevy_state::app::AppExtStates;
                    app.add_sub_state::<[<$base State>]>();

                    <Self as [<$base StatePluginExt>]>::configure(self, app);
                }
            }
        }
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __impl_state_app_ext {
    (
        $base:ident {
            $( $state:ident ),* $(,)?
        }
    ) => {
        $crate::__private::paste::paste! {
            pub trait [<$base StateAppExt>] {
                $(
                    fn [<on_enter_ $base:snake _ $state:snake>]<M>(
                        &mut self,
                        systems: impl $crate::__private::bevy_ecs::schedule::IntoScheduleConfigs<
                            $crate::__private::bevy_ecs::system::ScheduleSystem,
                            M
                        >,
                    ) -> &mut Self;

                    fn [<on_exit_ $base:snake _ $state:snake>]<M>(
                        &mut self,
                        systems: impl $crate::__private::bevy_ecs::schedule::IntoScheduleConfigs<
                            $crate::__private::bevy_ecs::system::ScheduleSystem,
                            M
                        >,
                    ) -> &mut Self;

                    fn [<on_update_ $base:snake _ $state:snake>]<M>(
                        &mut self,
                        systems: impl $crate::__private::bevy_ecs::schedule::IntoScheduleConfigs<
                            $crate::__private::bevy_ecs::system::ScheduleSystem,
                            M
                        >,
                    ) -> &mut Self;

                    fn [<on_fixed_ $base:snake _ $state:snake>]<M>(
                        &mut self,
                        systems: impl $crate::__private::bevy_ecs::schedule::IntoScheduleConfigs<
                            $crate::__private::bevy_ecs::system::ScheduleSystem,
                            M
                        >,
                    ) -> &mut Self;

                    fn [<on_pre_update_ $base:snake _ $state:snake>]<M>(
                        &mut self,
                        systems: impl $crate::__private::bevy_ecs::schedule::IntoScheduleConfigs<
                            $crate::__private::bevy_ecs::system::ScheduleSystem,
                            M
                        >,
                    ) -> &mut Self;

                    fn [<on_post_update_ $base:snake _ $state:snake>]<M>(
                        &mut self,
                        systems: impl $crate::__private::bevy_ecs::schedule::IntoScheduleConfigs<
                            $crate::__private::bevy_ecs::system::ScheduleSystem,
                            M
                        >,
                    ) -> &mut Self;

                    $crate::__on_gui_trait_item!($base, $state);
                )*
            }

            impl [<$base StateAppExt>] for $crate::__private::bevy_app::App {
                $(
                    fn [<on_enter_ $base:snake _ $state:snake>]<M>(
                        &mut self,
                        systems: impl $crate::__private::bevy_ecs::schedule::IntoScheduleConfigs<
                            $crate::__private::bevy_ecs::system::ScheduleSystem,
                            M
                        >,
                    ) -> &mut Self {
                        self.add_systems(
                            $crate::__private::bevy_state::prelude::OnEnter(
                                [<$base State>]::$state
                            ),
                            systems
                        )
                    }

                    fn [<on_exit_ $base:snake _ $state:snake>]<M>(
                        &mut self,
                        systems: impl $crate::__private::bevy_ecs::schedule::IntoScheduleConfigs<
                            $crate::__private::bevy_ecs::system::ScheduleSystem,
                            M
                        >,
                    ) -> &mut Self {
                        self.add_systems(
                            $crate::__private::bevy_state::prelude::OnExit(
                                [<$base State>]::$state
                            ),
                            systems
                        )
                    }

                    fn [<on_update_ $base:snake _ $state:snake>]<M>(
                        &mut self,
                        systems: impl $crate::__private::bevy_ecs::schedule::IntoScheduleConfigs<
                            $crate::__private::bevy_ecs::system::ScheduleSystem,
                            M
                        >,
                    ) -> &mut Self {
                        self.add_systems(
                            $crate::__private::bevy_app::Update,
                            systems.run_if(
                                $crate::__private::bevy_state::condition::in_state(
                                    [<$base State>]::$state
                                )
                            )
                        )
                    }

                    fn [<on_fixed_ $base:snake _ $state:snake>]<M>(
                        &mut self,
                        systems: impl $crate::__private::bevy_ecs::schedule::IntoScheduleConfigs<
                            $crate::__private::bevy_ecs::system::ScheduleSystem,
                            M
                        >,
                    ) -> &mut Self {
                        self.add_systems(
                            $crate::__private::bevy_app::FixedUpdate,
                            systems.run_if(
                                $crate::__private::bevy_state::condition::in_state(
                                    [<$base State>]::$state
                                )
                            )
                        )
                    }

                    fn [<on_pre_update_ $base:snake _ $state:snake>]<M>(
                        &mut self,
                        systems: impl $crate::__private::bevy_ecs::schedule::IntoScheduleConfigs<
                            $crate::__private::bevy_ecs::system::ScheduleSystem,
                            M
                        >,
                    ) -> &mut Self {
                        self.add_systems(
                            $crate::__private::bevy_app::PreUpdate,
                            systems.run_if(
                                $crate::__private::bevy_state::condition::in_state(
                                    [<$base State>]::$state
                                )
                            )
                        )
                    }

                    fn [<on_post_update_ $base:snake _ $state:snake>]<M>(
                        &mut self,
                        systems: impl $crate::__private::bevy_ecs::schedule::IntoScheduleConfigs<
                            $crate::__private::bevy_ecs::system::ScheduleSystem,
                            M
                        >,
                    ) -> &mut Self {
                        self.add_systems(
                            $crate::__private::bevy_app::PostUpdate,
                            systems.run_if(
                                $crate::__private::bevy_state::condition::in_state(
                                    [<$base State>]::$state
                                )
                            )
                        )
                    }

                    $crate::__on_gui_impl_item!($base, $state);
                )*
            }
        }
    };
}

#[doc(hidden)]
#[macro_export]
#[cfg(feature = "bevy_egui")]
macro_rules! __on_gui_trait_item {
    ($base:ident, $state:ident) => {
        $crate::__private::paste::paste! {
            fn [<on_gui_ $base:snake _ $state:snake>]<M>(
                &mut self,
                systems: impl $crate::__private::bevy_ecs::schedule::IntoScheduleConfigs<
                    $crate::__private::bevy_ecs::system::ScheduleSystem,
                    M
                >,
            ) -> &mut Self;
        }
    };
}

#[doc(hidden)]
#[macro_export]
#[cfg(not(feature = "bevy_egui"))]
macro_rules! __on_gui_trait_item {
    ($base:ident, $state:ident) => {};
}

#[doc(hidden)]
#[macro_export]
#[cfg(feature = "bevy_egui")]
macro_rules! __on_gui_impl_item {
    ($base:ident, $state:ident) => {
        $crate::__private::paste::paste! {
            fn [<on_gui_ $base:snake _ $state:snake>]<M>(
                &mut self,
                systems: impl $crate::__private::bevy_ecs::schedule::IntoScheduleConfigs<
                    $crate::__private::bevy_ecs::system::ScheduleSystem,
                    M
                >,
            ) -> &mut Self {
                self.add_systems(
                    $crate::__private::bevy_egui::EguiPrimaryContextPass,
                    systems.run_if(
                        $crate::__private::bevy_state::condition::in_state(
                            [<$base State>]::$state
                        )
                    )
                )
            }
        }
    };
}

#[doc(hidden)]
#[macro_export]
#[cfg(not(feature = "bevy_egui"))]
macro_rules! __on_gui_impl_item {
    ($base:ident, $state:ident) => {};
}

#[doc(hidden)]
#[macro_export]
#[cfg(feature = "serialize")]
macro_rules! __maybe_derive_serde {
    ($($item:tt)*) => {
        #[derive($crate::__private::serde::Serialize, $crate::__private::serde::Deserialize)]
        $($item)*
    };
}

#[doc(hidden)]
#[macro_export]
#[cfg(not(feature = "serialize"))]
macro_rules! __maybe_derive_serde {
    ($($item:tt)*) => {
        $($item)*
    };
}
