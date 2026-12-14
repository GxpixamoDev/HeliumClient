use horizon_client::items::ItemStack;

/// The content area of the item tooltip under the pointer in the most recent HUD frame.
#[derive(Default)]
pub(in crate::game) struct TooltipScroll {
    item: Option<ItemStack>,
    active: bool,
    cursor: (f32, f32),
    offset: [f32; 2],
    limit: [f32; 2],
}

impl TooltipScroll {
    pub(in crate::game) fn begin_frame(&mut self) {
        if !self.active {
            self.item = None;
            self.offset = [0.; 2];
        }
        self.active = false;
    }

    pub(in crate::game) fn viewport(
        &mut self,
        item: &ItemStack,
        mouse: (f32, f32),
        content: [f32; 2],
        screen: (f32, f32),
    ) -> ([f32; 2], [f32; 2]) {
        let viewport = [
            content[0].min((screen.0 - 12.).max(1.)),
            content[1].min((screen.1 - 12.).max(1.)),
        ];
        self.limit = [content[0] - viewport[0], content[1] - viewport[1]];
        self.active = self.limit != [0.; 2];
        if !self.active {
            self.item = None;
            self.offset = [0.; 2];
            return (viewport, self.offset);
        }
        if self.item.as_ref() != Some(item) {
            self.item = Some(item.clone());
            self.offset = [0.; 2];
        }
        self.cursor = mouse;
        for (v, limit) in self.offset.iter_mut().zip(self.limit) {
            *v = v.clamp(0., limit);
        }
        (viewport, self.offset)
    }

    pub(in crate::game) fn wheel(
        &mut self,
        mouse: (f32, f32),
        dx: f32,
        dy: f32,
        shift: bool,
    ) -> bool {
        if !self.active
            || (self.cursor.0 - mouse.0).abs() > 1.
            || (self.cursor.1 - mouse.1).abs() > 1.
        {
            return false;
        }
        let horizontal = shift || self.limit[1] == 0.;
        let delta = [
            dx + if horizontal { dy } else { 0. },
            if horizontal { 0. } else { dy },
        ];
        if !delta
            .iter()
            .zip(self.limit)
            .any(|(step, limit)| *step != 0. && limit > 0.)
        {
            return false;
        }
        for i in 0..2 {
            self.offset[i] = (self.offset[i] - delta[i] * 12.).clamp(0., self.limit[i]);
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn helium_tooltips_scroll_both_axes_and_reset_on_a_different_stack() {
        let mut state = TooltipScroll::default();
        let item = ItemStack::new("minecraft:stone", 1);
        let at = (20., 30.);
        let size = [130., 230.];
        assert_eq!(
            state.viewport(&item, at, size, (112., 112.)).0,
            [100., 100.]
        );
        assert!(state.wheel(at, 0., -20., false));
        assert!(state.wheel(at, 0., -1., true));
        assert_eq!(state.viewport(&item, at, size, (112., 112.)).1, [12., 130.]);
        assert!(!state.wheel((24., 30.), 0., 1., false));
        let second = ItemStack::new("minecraft:paper", 1);
        assert_eq!(state.viewport(&second, at, size, (112., 112.)).1, [0., 0.]);
        state.begin_frame();
        state.begin_frame();
        assert!(!state.wheel(at, 0., 1., false));
    }
}
