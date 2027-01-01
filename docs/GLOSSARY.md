# Titubo

Creatures made of bones learn to walk by evolution.

## Language

**Creature**:
A **Head** and the **Bones** hanging from it, as designed by the user.
_Avoid_: Object, agent, model

**Head**:
The round root of a **Creature**. If it touches the ground, the **Attempt** is over.

**Bone**:
A rigid segment of a **Creature**, attached to its parent by a **Joint**.
_Avoid_: Limb, line

**Joint**:
The place where a **Bone** turns against its parent, moved by a **Muscle**.

**Muscle**:
What turns a **Joint** toward the angle the **Brain** asks for.
_Avoid_: Motor

**Brain**:
The neural network that drives the **Muscles** of one **Creature**.
_Avoid_: Model, genome

**Attempt**:
One **Brain** trying to get as far as it can.
_Avoid_: Run, episode

**Generation**:
One **Attempt** by every **Brain** of the population, followed by selection and mutation.

**Track**:
The ground a **Creature** walks, a sequence of **Pieces**.
_Avoid_: Terrain, level, map

**Piece**:
One section of a **Track**: flat, hill, steps up, steps down or rubble.
_Avoid_: Segment, tile

**Race**:
Saved **Creatures** on the same **Track** at once, without further learning.
