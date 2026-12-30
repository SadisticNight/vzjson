#![forbid(unsafe_code)]

use vstd::prelude::*;

verus! {

pub const MUT_NONE: u32 = u32::MAX;

pub struct MutNode {
    pub next: u32,
    pub prev: u32,
    pub tail: u32,
    pub len: u32,
}

pub fn mut_node_empty() -> (n: MutNode)
    ensures
        n.next == MUT_NONE,
        n.prev == MUT_NONE,
        n.tail == MUT_NONE,
        n.len == 0u32,
{
    MutNode {
        next: MUT_NONE,
        prev: MUT_NONE,
        tail: MUT_NONE,
        len: 0,
    }
}

pub open spec fn container_wf(nodes: Seq<MutNode>, ctn: int) -> bool {
    0 <= ctn < nodes.len()
    && (nodes[ctn].len == 0 <==> nodes[ctn].tail == MUT_NONE)
    && (nodes[ctn].len > 0 ==> (
        (nodes[ctn].tail as int) < nodes.len()
        && (nodes[nodes[ctn].tail as int].next as int) < nodes.len()
        && (nodes[nodes[nodes[ctn].tail as int].next as int].prev as int) == (nodes[ctn].tail as int)
        && (nodes[ctn].len == 1 ==> (nodes[nodes[ctn].tail as int].next as int) == (nodes[ctn].tail as int))
    ))
}

pub fn check_container_wf(nodes: &[MutNode], ctn: usize) -> (ok: bool)
    ensures
        ok <==> container_wf(nodes@, ctn as int),
{
    if ctn >= nodes.len() {
        return false;
    }
    let c_len = nodes[ctn].len;
    let c_tail = nodes[ctn].tail;
    if c_len == 0 {
        return c_tail == MUT_NONE;
    }
    if c_tail == MUT_NONE {
        return false;
    }
    let tail_idx = c_tail as usize;
    if tail_idx >= nodes.len() {
        return false;
    }
    let head_idx = nodes[tail_idx].next as usize;
    if head_idx >= nodes.len() {
        return false;
    }
    if nodes[head_idx].prev != c_tail {
        return false;
    }
    if c_len == 1 && head_idx != tail_idx {
        return false;
    }
    true
}

pub fn link_first_child(
    ctn_node: MutNode,
    child_node: MutNode,
    child_idx: u32,
) -> (res: Option<(MutNode, MutNode)>)
    ensures
        res.is_some() <==> (
            ctn_node.len == 0u32
            && ctn_node.tail == MUT_NONE
            && child_node.next == MUT_NONE
            && child_node.prev == MUT_NONE
            && child_idx != MUT_NONE
        ),
        res.is_some() ==> ({
            let (new_ctn, new_child) = res.unwrap();
            new_ctn.len == 1u32
            && new_ctn.tail == child_idx
            && new_ctn.next == ctn_node.next
            && new_ctn.prev == ctn_node.prev
            && new_child.next == child_idx
            && new_child.prev == child_idx
            && new_child.tail == child_node.tail
            && new_child.len == child_node.len
        }),
{
    if ctn_node.len != 0u32
        || ctn_node.tail != MUT_NONE
        || child_node.next != MUT_NONE
        || child_node.prev != MUT_NONE
        || child_idx == MUT_NONE
    {
        return None;
    }
    let new_ctn = MutNode {
        next: ctn_node.next,
        prev: ctn_node.prev,
        tail: child_idx,
        len: 1u32,
    };
    let new_child = MutNode {
        next: child_idx,
        prev: child_idx,
        tail: child_node.tail,
        len: child_node.len,
    };
    Some((new_ctn, new_child))
}

pub fn link_second_child(
    ctn_node: MutNode,
    only_node: MutNode,
    child_node: MutNode,
    only_idx: u32,
    child_idx: u32,
) -> (res: Option<(MutNode, MutNode, MutNode)>)
    ensures
        res.is_some() <==> (
            ctn_node.len == 1u32
            && ctn_node.tail == only_idx
            && only_idx != MUT_NONE
            && child_idx != MUT_NONE
            && child_idx != only_idx
            && only_node.next == only_idx
            && only_node.prev == only_idx
            && child_node.next == MUT_NONE
            && child_node.prev == MUT_NONE
        ),
        res.is_some() ==> ({
            let (new_ctn, new_only, new_child) = res.unwrap();
            new_ctn.len == 2u32
            && new_ctn.tail == child_idx
            && new_only.next == child_idx
            && new_only.prev == child_idx
            && new_child.next == only_idx
            && new_child.prev == only_idx
        }),
{
    if ctn_node.len != 1u32
        || ctn_node.tail != only_idx
        || only_idx == MUT_NONE
        || child_idx == MUT_NONE
        || child_idx == only_idx
        || only_node.next != only_idx
        || only_node.prev != only_idx
        || child_node.next != MUT_NONE
        || child_node.prev != MUT_NONE
    {
        return None;
    }
    let new_ctn = MutNode {
        next: ctn_node.next,
        prev: ctn_node.prev,
        tail: child_idx,
        len: 2u32,
    };
    let new_only = MutNode {
        next: child_idx,
        prev: child_idx,
        tail: only_node.tail,
        len: only_node.len,
    };
    let new_child = MutNode {
        next: only_idx,
        prev: only_idx,
        tail: child_node.tail,
        len: child_node.len,
    };
    Some((new_ctn, new_only, new_child))
}

pub fn link_append_child(
    ctn_node: MutNode,
    tail_node: MutNode,
    head_node: MutNode,
    child_node: MutNode,
    tail_idx: u32,
    head_idx: u32,
    child_idx: u32,
) -> (res: Option<(MutNode, MutNode, MutNode, MutNode)>)
    ensures
        res.is_some() <==> (
            ctn_node.len >= 2u32
            && ctn_node.len < u32::MAX
            && ctn_node.tail == tail_idx
            && tail_idx != MUT_NONE
            && head_idx != MUT_NONE
            && child_idx != MUT_NONE
            && tail_idx != head_idx
            && child_idx != tail_idx
            && child_idx != head_idx
            && tail_node.next == head_idx
            && head_node.prev == tail_idx
            && child_node.next == MUT_NONE
            && child_node.prev == MUT_NONE
        ),
        res.is_some() ==> ({
            let (new_ctn, new_tail, new_head, new_child) = res.unwrap();
            new_ctn.len == ctn_node.len + 1u32
            && new_ctn.tail == child_idx
            && new_tail.next == child_idx
            && new_tail.prev == tail_node.prev
            && new_child.prev == tail_idx
            && new_child.next == head_idx
            && new_head.prev == child_idx
            && new_head.next == head_node.next
        }),
{
    if ctn_node.len < 2u32
        || ctn_node.len == u32::MAX
        || ctn_node.tail != tail_idx
        || tail_idx == MUT_NONE
        || head_idx == MUT_NONE
        || child_idx == MUT_NONE
        || tail_idx == head_idx
        || child_idx == tail_idx
        || child_idx == head_idx
        || tail_node.next != head_idx
        || head_node.prev != tail_idx
        || child_node.next != MUT_NONE
        || child_node.prev != MUT_NONE
    {
        return None;
    }
    let new_ctn = MutNode {
        next: ctn_node.next,
        prev: ctn_node.prev,
        tail: child_idx,
        len: ctn_node.len + 1u32,
    };
    let new_tail = MutNode {
        next: child_idx,
        prev: tail_node.prev,
        tail: tail_node.tail,
        len: tail_node.len,
    };
    let new_head = MutNode {
        next: head_node.next,
        prev: child_idx,
        tail: head_node.tail,
        len: head_node.len,
    };
    let new_child = MutNode {
        next: head_idx,
        prev: tail_idx,
        tail: child_node.tail,
        len: child_node.len,
    };
    Some((new_ctn, new_tail, new_head, new_child))
}

pub fn unlink_only_child(
    ctn_node: MutNode,
    child_node: MutNode,
    child_idx: u32,
) -> (res: Option<(MutNode, MutNode)>)
    ensures
        res.is_some() <==> (
            ctn_node.len == 1u32
            && ctn_node.tail == child_idx
            && child_idx != MUT_NONE
            && child_node.next == child_idx
            && child_node.prev == child_idx
        ),
        res.is_some() ==> ({
            let (new_ctn, new_child) = res.unwrap();
            new_ctn.len == 0u32
            && new_ctn.tail == MUT_NONE
            && new_child.next == MUT_NONE
            && new_child.prev == MUT_NONE
        }),
{
    if ctn_node.len != 1u32
        || ctn_node.tail != child_idx
        || child_idx == MUT_NONE
        || child_node.next != child_idx
        || child_node.prev != child_idx
    {
        return None;
    }
    let new_ctn = MutNode {
        next: ctn_node.next,
        prev: ctn_node.prev,
        tail: MUT_NONE,
        len: 0u32,
    };
    let new_child = MutNode {
        next: MUT_NONE,
        prev: MUT_NONE,
        tail: child_node.tail,
        len: child_node.len,
    };
    Some((new_ctn, new_child))
}

pub proof fn lemma_link_first_preserves_wf(nodes: Seq<MutNode>, ctn: int, child: int)
    requires
        0 <= ctn < nodes.len(),
        0 <= child < nodes.len(),
        ctn != child,
        nodes.len() <= u32::MAX as int,
        nodes[ctn].len == 0u32,
        nodes[ctn].tail == MUT_NONE,
        nodes[child].next == MUT_NONE,
        nodes[child].prev == MUT_NONE,
    ensures
        ({
            let new_ctn = MutNode {
                next: nodes[ctn].next,
                prev: nodes[ctn].prev,
                tail: child as u32,
                len: 1u32,
            };
            let new_child = MutNode {
                next: child as u32,
                prev: child as u32,
                tail: nodes[child].tail,
                len: nodes[child].len,
            };
            let updated = nodes.update(child, new_child).update(ctn, new_ctn);
            container_wf(updated, ctn)
        }),
{
}

pub fn doc_skip_bounds(idx: usize, subtree_nodes: usize, total_vals: usize) -> (next: Option<usize>)
    ensures
        (idx < total_vals && subtree_nodes >= 1usize && subtree_nodes <= total_vals - idx) <==> next.is_some(),
        next.is_some() ==> (
            next.unwrap() == idx + subtree_nodes
            && idx < next.unwrap()
            && next.unwrap() <= total_vals
        ),
{
    if idx < total_vals && subtree_nodes >= 1usize && subtree_nodes <= total_vals - idx {
        Some(idx + subtree_nodes)
    } else {
        None
    }
}

pub fn unlink_middle_child(
    ctn_node: MutNode,
    prev_node: MutNode,
    target_node: MutNode,
    next_node: MutNode,
    prev_idx: u32,
    target_idx: u32,
    next_idx: u32,
) -> (res: Option<(MutNode, MutNode, MutNode, MutNode)>)
    ensures
        res.is_some() <==> (
            ctn_node.len >= 2u32
            && prev_idx != MUT_NONE
            && target_idx != MUT_NONE
            && next_idx != MUT_NONE
            && prev_idx != target_idx
            && target_idx != next_idx
            && prev_node.next == target_idx
            && target_node.prev == prev_idx
            && target_node.next == next_idx
            && next_node.prev == target_idx
        ),
        res.is_some() ==> ({
            let (new_ctn, new_prev, new_target, new_next) = res.unwrap();
            new_ctn.len == ctn_node.len - 1u32
            && new_ctn.tail == if ctn_node.tail == target_idx { prev_idx } else { ctn_node.tail }
            && new_ctn.next == ctn_node.next
            && new_ctn.prev == ctn_node.prev
            && new_prev.next == next_idx
            && new_prev.prev == prev_node.prev
            && new_next.prev == prev_idx
            && new_next.next == next_node.next
            && new_target.next == MUT_NONE
            && new_target.prev == MUT_NONE
        }),
{
    if ctn_node.len < 2u32
        || prev_idx == MUT_NONE
        || target_idx == MUT_NONE
        || next_idx == MUT_NONE
        || prev_idx == target_idx
        || target_idx == next_idx
        || prev_node.next != target_idx
        || target_node.prev != prev_idx
        || target_node.next != next_idx
        || next_node.prev != target_idx
    {
        return None;
    }
    let new_ctn = MutNode {
        next: ctn_node.next,
        prev: ctn_node.prev,
        tail: if ctn_node.tail == target_idx { prev_idx } else { ctn_node.tail },
        len: ctn_node.len - 1u32,
    };
    let new_prev = MutNode {
        next: next_idx,
        prev: prev_node.prev,
        tail: prev_node.tail,
        len: prev_node.len,
    };
    let new_target = MutNode {
        next: MUT_NONE,
        prev: MUT_NONE,
        tail: target_node.tail,
        len: target_node.len,
    };
    let new_next = MutNode {
        next: next_node.next,
        prev: prev_idx,
        tail: next_node.tail,
        len: next_node.len,
    };
    Some((new_ctn, new_prev, new_target, new_next))
}

pub fn rotate_tail(ctn_node: MutNode, new_tail_idx: u32) -> (res: Option<MutNode>)
    ensures
        res.is_some() <==> (ctn_node.len >= 2u32 && new_tail_idx != MUT_NONE),
        res.is_some() ==> ({
            let new_ctn = res.unwrap();
            new_ctn.len == ctn_node.len
            && new_ctn.tail == new_tail_idx
            && new_ctn.next == ctn_node.next
            && new_ctn.prev == ctn_node.prev
        }),
{
    if ctn_node.len < 2u32 || new_tail_idx == MUT_NONE {
        return None;
    }
    Some(MutNode {
        next: ctn_node.next,
        prev: ctn_node.prev,
        tail: new_tail_idx,
        len: ctn_node.len,
    })
}

pub fn arr_remove_range_bounds(arr_len: usize, idx: usize, count: usize) -> (new_len: Option<usize>)
    ensures
        new_len.is_some() <==> (idx <= arr_len && count <= arr_len - idx),
        new_len.is_some() ==> new_len.unwrap() == arr_len - count,
{
    if idx <= arr_len && count <= arr_len - idx {
        Some(arr_len - count)
    } else {
        None
    }
}

pub fn replace_linked_child(
    ctn_node: MutNode,
    prev_node: MutNode,
    old_node: MutNode,
    next_node: MutNode,
    new_node: MutNode,
    prev_idx: u32,
    old_idx: u32,
    next_idx: u32,
    new_idx: u32,
) -> (res: Option<(MutNode, MutNode, MutNode, MutNode, MutNode)>)
    ensures
        res.is_some() <==> (
            ctn_node.len >= 2u32
            && ctn_node.tail != MUT_NONE
            && prev_idx != MUT_NONE
            && old_idx != MUT_NONE
            && next_idx != MUT_NONE
            && new_idx != MUT_NONE
            && prev_idx != old_idx
            && old_idx != next_idx
            && new_idx != prev_idx
            && new_idx != old_idx
            && new_idx != next_idx
            && prev_node.next == old_idx
            && old_node.prev == prev_idx
            && old_node.next == next_idx
            && next_node.prev == old_idx
            && new_node.next == MUT_NONE
            && new_node.prev == MUT_NONE
        ),
        res.is_some() ==> ({
            let (new_ctn, new_prev, new_old, new_next, new_new) = res.unwrap();
            new_ctn.len == ctn_node.len
            && new_ctn.tail == if ctn_node.tail == old_idx { new_idx } else { ctn_node.tail }
            && new_ctn.next == ctn_node.next
            && new_ctn.prev == ctn_node.prev
            && new_prev.next == new_idx
            && new_prev.prev == prev_node.prev
            && new_next.prev == new_idx
            && new_next.next == next_node.next
            && new_new.prev == prev_idx
            && new_new.next == next_idx
            && new_old.next == MUT_NONE
            && new_old.prev == MUT_NONE
        }),
{
    if ctn_node.len < 2u32
        || ctn_node.tail == MUT_NONE
        || prev_idx == MUT_NONE
        || old_idx == MUT_NONE
        || next_idx == MUT_NONE
        || new_idx == MUT_NONE
        || prev_idx == old_idx
        || old_idx == next_idx
        || new_idx == prev_idx
        || new_idx == old_idx
        || new_idx == next_idx
        || prev_node.next != old_idx
        || old_node.prev != prev_idx
        || old_node.next != next_idx
        || next_node.prev != old_idx
        || new_node.next != MUT_NONE
        || new_node.prev != MUT_NONE
    {
        return None;
    }
    let new_ctn = MutNode {
        next: ctn_node.next,
        prev: ctn_node.prev,
        tail: if ctn_node.tail == old_idx { new_idx } else { ctn_node.tail },
        len: ctn_node.len,
    };
    let new_prev = MutNode {
        next: new_idx,
        prev: prev_node.prev,
        tail: prev_node.tail,
        len: prev_node.len,
    };
    let new_old = MutNode {
        next: MUT_NONE,
        prev: MUT_NONE,
        tail: old_node.tail,
        len: old_node.len,
    };
    let new_next = MutNode {
        next: next_node.next,
        prev: new_idx,
        tail: next_node.tail,
        len: next_node.len,
    };
    let new_new = MutNode {
        next: next_idx,
        prev: prev_idx,
        tail: new_node.tail,
        len: new_node.len,
    };
    Some((new_ctn, new_prev, new_old, new_next, new_new))
}

pub fn pool_alc_budget_check(used: usize, add: usize, limit: usize) -> (next: Option<usize>)
    ensures
        (used <= limit && add <= limit - used) <==> next.is_some(),
        next.is_some() ==> next.unwrap() == used + add,
{
    if used <= limit && add <= limit - used {
        Some(used + add)
    } else {
        None
    }
}

} // verus!
