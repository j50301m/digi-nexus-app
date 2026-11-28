use super::*;

/// An ordinary processing alternative whose card can be chosen alongside a printed cost.
pub enum ProcessingSelection {
    ReturnTrashToHand {
        accept: fn(LiveCard<'_>) -> bool,
    },
    PlayUnderTamer {
        candidates: fn(&Ctx) -> Vec<(Iid, usize)>,
    },
}

/// Only costs with complete, upfront selections can enter a combined alternative choice.
/// The private clause keeps the same payment declaration used by the receipt executor.
pub struct SelectionPayment<S: 'static = ()> {
    clause: CostClause<S>,
}

impl<S: 'static> SelectionPayment<S> {
    pub const fn trash_hand(
        clause: CostClauseId,
        accept: fn(&Ctx, LiveCard<'_>) -> bool,
        prompt: &'static PromptRef,
        benefit: &'static EffectStage<S>,
    ) -> Self {
        Self {
            clause: CostClause {
                clause,
                offer: CostOffer::Required,
                payment: CostPlan::One(CostPart::TrashHand {
                    accept,
                    count: CostCardCount::Exact(1),
                    auto_single: false,
                    prompt,
                }),
                benefit,
            },
        }
    }

    pub const fn unsuspend_together(
        clause: CostClauseId,
        subjects: &'static [CostPlacementHost],
        benefit: &'static EffectStage<S>,
    ) -> Self {
        Self {
            clause: CostClause {
                clause,
                offer: CostOffer::Required,
                payment: CostPlan::One(CostPart::UnsuspendTogether { subjects }),
                benefit,
            },
        }
    }
}

/// Select both an alternative and all of its subjects in the same decision.
/// Declining resolves without processing; an empty set of alternatives does not ask a question.
pub struct SelectionAlternative<S: 'static = ()> {
    pub prompt: &'static PromptRef,
    pub processing: (&'static PromptRef, ProcessingSelection),
    pub payment: (&'static PromptRef, SelectionPayment<S>),
}

struct Tile {
    card: CardId,
    zone: CardZone,
    location: Option<PickLocation>,
}

struct Selection {
    indices: Vec<usize>,
    ops: Vec<Op>,
    payment: bool,
}

impl<S: 'static> SelectionAlternative<S> {
    pub(super) fn enter(
        &'static self,
        ctx: &Ctx,
        activation: Option<&ActivationCtx>,
        input: StageInput<S>,
    ) -> RunResult {
        let mut tiles = Vec::new();
        let mut selections = Vec::new();
        let mut add_processing = |tile, op| {
            selections.push(Selection {
                indices: vec![tiles.len()],
                ops: vec![op],
                payment: false,
            });
            tiles.push(tile);
        };
        match &self.processing.1 {
            ProcessingSelection::ReturnTrashToHand { accept } => {
                for (index, card) in ctx.game.trash(ctx.controller).iter().enumerate() {
                    if ctx.registry.get(card).is_some_and(accept) {
                        add_processing(
                            Tile {
                                card: card.clone(),
                                zone: CardZone::Trash,
                                location: None,
                            },
                            Op::MoveToHand {
                                player: ctx.controller,
                                zone: CardZone::Trash,
                                indices: vec![index],
                            },
                        );
                    }
                }
            }
            ProcessingSelection::PlayUnderTamer { candidates } => {
                for (host, position) in candidates(ctx) {
                    let Some(card) = ctx.game.instance(&host).and_then(|inst| {
                        inst.under_cards_with_ids(ctx.registry)
                            .find(|(index, _, _)| *index == position)
                            .map(|(_, id, _)| id.to_owned())
                    }) else {
                        continue;
                    };
                    let Some(selected) = ctx.selected_under(&host, position) else {
                        continue;
                    };
                    add_processing(
                        Tile {
                            card,
                            zone: CardZone::UnderTamer,
                            location: Some(PickLocation {
                                iid: host,
                                position: Some(position),
                            }),
                        },
                        Op::PlayUnderTamerCardAsDigimon { card: selected },
                    );
                }
            }
        }
        let processing_end = tiles.len();
        let clause = &self.payment.1.clause;
        if clause.available(ctx) {
            match &clause.payment {
                CostPlan::One(CostPart::TrashHand { accept, .. }) => {
                    for (index, card) in ctx.game.own_hand().iter().enumerate() {
                        if ctx
                            .registry
                            .get(card)
                            .is_some_and(|definition| accept(ctx, definition))
                        {
                            selections.push(Selection {
                                indices: vec![tiles.len()],
                                payment: true,
                                ops: vec![Op::TrashFromHand {
                                    player: ctx.controller,
                                    indices: vec![index],
                                }],
                            });
                            tiles.push(Tile {
                                card: card.clone(),
                                zone: CardZone::Hand,
                                location: None,
                            });
                        }
                    }
                }
                CostPlan::One(CostPart::UnsuspendTogether { subjects }) => {
                    let candidates: Vec<_> = subjects
                        .iter()
                        .map(|subject| CostPart::unsuspend_candidates(ctx, subject))
                        .collect();
                    let mut targets = Vec::new();
                    for iid in candidates.iter().flatten() {
                        if !targets.contains(iid)
                            && let Some(card) = ctx.iid_top_card(iid)
                        {
                            targets.push(iid.clone());
                            tiles.push(Tile {
                                card,
                                zone: CardZone::Battle,
                                location: Some(PickLocation {
                                    iid: iid.clone(),
                                    position: None,
                                }),
                            });
                        }
                    }
                    let mut combinations: Vec<Vec<Iid>> = vec![Vec::new()];
                    for role in candidates {
                        combinations = combinations
                            .into_iter()
                            .flat_map(|selected| {
                                role.iter()
                                    .filter(|iid| !selected.contains(iid))
                                    .map(|iid| {
                                        let mut next = selected.clone();
                                        next.push(iid.clone());
                                        next
                                    })
                                    .collect::<Vec<_>>()
                            })
                            .collect();
                    }
                    for selected in combinations {
                        let mut indices: Vec<_> = selected
                            .iter()
                            .filter_map(|iid| {
                                targets
                                    .iter()
                                    .position(|target| *target == *iid)
                                    .map(|index| processing_end + index)
                            })
                            .collect();
                        indices.sort_unstable();
                        if indices.len() == subjects.len()
                            && !selections.iter().any(|choice| choice.indices == indices)
                        {
                            selections.push(Selection {
                                indices,
                                payment: true,
                                ops: Simultaneous::Unsuspend { targets: selected }.into_ops(),
                            });
                        }
                    }
                }
                // The private constructors above only admit these complete selections.
                _ => {}
            }
        }
        if selections.is_empty() {
            return Ok(Outcome::Nothing);
        }
        let payment_max = selections
            .iter()
            .filter(|choice| choice.payment)
            .map(|choice| choice.indices.len())
            .max()
            .unwrap_or(0);
        let select = |ctx: &Ctx<'_>, mut input: StageInput<S>| -> RunResult {
            let result = ctx
                .pick_grouped_combinations_prompt(
                    tiles.iter().map(|tile| tile.card.clone()).collect(),
                    vec![
                        PromptGroup::selection(
                            self.processing.0,
                            (0..processing_end).collect(),
                            (0, 1),
                        ),
                        PromptGroup::selection(
                            self.payment.0,
                            (processing_end..tiles.len()).collect(),
                            (0, u8::try_from(payment_max).unwrap_or(u8::MAX)),
                        ),
                    ],
                    tiles.iter().map(|tile| tile.zone).collect(),
                    selections
                        .iter()
                        .map(|choice| choice.indices.clone())
                        .collect(),
                    self.prompt,
                )
                .map_err(|mut needed| {
                    if let DecisionKind::ChooseGrouped {
                        locations,
                        headings_always,
                        ..
                    } = &mut needed.0.kind
                    {
                        *locations = ctx.wire_locations(
                            tiles.iter().map(|tile| tile.location.clone()).collect(),
                        );
                        *headings_always = true;
                    }
                    needed
                });
            let mut selected = if matches!(
                &self.processing.1,
                ProcessingSelection::PlayUnderTamer { .. }
            ) {
                ctx.for_play_role(ctx.controller, CardZone::UnderTamer, 0, result)?
            } else {
                result?
            };
            selected.sort_unstable();
            let Some(selection) = selections
                .into_iter()
                .find(|choice| choice.indices == selected)
            else {
                return Ok(Outcome::Nothing);
            };
            if !selection.payment {
                return Ok(Outcome::Sequence(selection.ops));
            }
            let CostPlan::One(_) = &clause.payment else {
                return Ok(Outcome::Nothing);
            };
            let mut requirements = PaymentRequirements::default();
            requirements.push(0..selection.ops.len());
            input.paid = None;
            Ok(CostPlan::pay_selected(
                selection.ops,
                requirements,
                &[],
                clause.benefit,
                input,
                None,
            ))
        };
        let selected = match activation {
            Some(activation) => activation.activate_selection_with(self.prompt, input, select)?,
            None => {
                ctx.offer_selection_with(PickIntent::OptionalStep, self.prompt, input, select)?
            }
        };
        Ok(match selected {
            crate::ctx::SelectionResult::Selected(outcome) => outcome,
            crate::ctx::SelectionResult::Declined(_) => Outcome::Nothing,
        })
    }

    pub(super) fn visit_costs(&'static self, visitor: &mut CostVisitor) {
        let clause = &self.payment.1.clause;
        visitor.clauses.push(CostClauseRef::Payment {
            clause: clause.clause,
            offer: &clause.offer,
            payment: &clause.payment,
        });
        clause.benefit.visit_costs(visitor);
    }
}
