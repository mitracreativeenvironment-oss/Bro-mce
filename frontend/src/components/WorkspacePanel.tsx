import { useCallback, useEffect, useState } from "react";
import { CheckSquare, StickyNote, Trash2 } from "lucide-react";
import {
  sendIpcRequest,
  type NoteRecord,
  type TaskRecord,
} from "../types/ipc";
import { StateView } from "./StateView";

interface WorkspacePanelProps {
  profileId: string;
  isPrivate: boolean;
}

export function WorkspacePanel({ profileId, isPrivate }: WorkspacePanelProps) {
  const [notes, setNotes] = useState<NoteRecord[]>([]);
  const [tasks, setTasks] = useState<TaskRecord[]>([]);
  const [noteTitle, setNoteTitle] = useState("");
  const [noteBody, setNoteBody] = useState("");
  const [taskTitle, setTaskTitle] = useState("");

  const refresh = useCallback(async () => {
    if (isPrivate) {
      setNotes([]);
      setTasks([]);
      return;
    }
    const [notesResp, tasksResp] = await Promise.all([
      sendIpcRequest<NoteRecord[]>({
        command: "workspace.list_notes",
        payload: { profile_id: profileId },
      }),
      sendIpcRequest<TaskRecord[]>({
        command: "workspace.list_tasks",
        payload: { profile_id: profileId },
      }),
    ]);
    if (notesResp?.status === "ok" && Array.isArray(notesResp.data)) {
      setNotes(notesResp.data);
    }
    if (tasksResp?.status === "ok" && Array.isArray(tasksResp.data)) {
      setTasks(tasksResp.data);
    }
  }, [profileId, isPrivate]);

  useEffect(() => {
    void refresh();
  }, [refresh]);

  if (isPrivate) {
    return (
      <div className="mx-auto max-w-3xl">
        <StateView
          state="empty"
          title="Workspace Disabled in Private Session"
          description="Notes and tasks are stored locally in workspace.db and are disabled during isolated private sessions."
        />
      </div>
    );
  }

  const addNote = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!noteTitle.trim()) return;
    const resp = await sendIpcRequest<NoteRecord[]>({
      command: "workspace.add_note",
      payload: {
        profile_id: profileId,
        title: noteTitle.trim(),
        body: noteBody.trim(),
      },
    });
    if (resp?.status === "ok" && Array.isArray(resp.data)) {
      setNotes(resp.data);
      setNoteTitle("");
      setNoteBody("");
    }
  };

  const deleteNote = async (id: number) => {
    const resp = await sendIpcRequest<NoteRecord[]>({
      command: "workspace.delete_note",
      payload: { profile_id: profileId, id },
    });
    if (resp?.status === "ok" && Array.isArray(resp.data)) {
      setNotes(resp.data);
    }
  };

  const addTask = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!taskTitle.trim()) return;
    const resp = await sendIpcRequest<TaskRecord[]>({
      command: "workspace.add_task",
      payload: { profile_id: profileId, title: taskTitle.trim() },
    });
    if (resp?.status === "ok" && Array.isArray(resp.data)) {
      setTasks(resp.data);
      setTaskTitle("");
    }
  };

  const toggleTask = async (task: TaskRecord) => {
    const resp = await sendIpcRequest<TaskRecord[]>({
      command: "workspace.toggle_task",
      payload: {
        profile_id: profileId,
        id: task.id,
        completed: !task.completed,
      },
    });
    if (resp?.status === "ok" && Array.isArray(resp.data)) {
      setTasks(resp.data);
    }
  };

  const deleteTask = async (id: number) => {
    const resp = await sendIpcRequest<TaskRecord[]>({
      command: "workspace.delete_task",
      payload: { profile_id: profileId, id },
    });
    if (resp?.status === "ok" && Array.isArray(resp.data)) {
      setTasks(resp.data);
    }
  };

  return (
    <div className="mx-auto grid max-w-4xl grid-cols-1 gap-6 md:grid-cols-2">
      {/* Notes */}
      <section className="space-y-3 rounded-[var(--rpb-radius-md)] border border-[var(--rpb-border-strong)] bg-[var(--rpb-surface)] p-4">
        <h2 className="flex items-center gap-2 text-sm font-semibold">
          <StickyNote className="h-4 w-4 text-[var(--rpb-accent)]" />
          Notes (workspace.db)
        </h2>
        <form onSubmit={(e) => void addNote(e)} className="space-y-2">
          <input
            type="text"
            value={noteTitle}
            onChange={(e) => setNoteTitle(e.target.value)}
            placeholder="Note title..."
            className="w-full rounded-[var(--rpb-radius-sm)] border border-[var(--rpb-border-strong)] bg-[var(--rpb-bg)] px-3 py-1.5 text-xs outline-none"
          />
          <textarea
            rows={2}
            value={noteBody}
            onChange={(e) => setNoteBody(e.target.value)}
            placeholder="Write note..."
            className="w-full rounded-[var(--rpb-radius-sm)] border border-[var(--rpb-border-strong)] bg-[var(--rpb-bg)] px-3 py-1.5 text-xs outline-none"
          />
          <button
            type="submit"
            className="rounded-[var(--rpb-radius-sm)] bg-[var(--rpb-accent)] px-3 py-1.5 text-xs font-medium text-white hover:bg-[var(--rpb-accent-hover)]"
          >
            Save Note
          </button>
        </form>
        <div className="space-y-2">
          {notes.length === 0 ? (
            <p className="text-xs text-[var(--rpb-fg-muted)]">No notes yet.</p>
          ) : (
            notes.map((n) => (
              <div
                key={n.id}
                className="rounded border border-[var(--rpb-border)] bg-[var(--rpb-bg)] p-2.5 text-xs"
              >
                <div className="flex items-start justify-between gap-2">
                  <span className="font-medium">{n.title}</span>
                  <button
                    type="button"
                    aria-label={`Delete note ${n.title}`}
                    onClick={() => void deleteNote(n.id)}
                    className="text-[var(--rpb-fg-muted)] hover:text-[var(--rpb-danger)]"
                  >
                    <Trash2 className="h-3.5 w-3.5" />
                  </button>
                </div>
                {n.body && (
                  <p className="mt-1 whitespace-pre-wrap text-[11px] text-[var(--rpb-fg-muted)]">
                    {n.body}
                  </p>
                )}
              </div>
            ))
          )}
        </div>
      </section>

      {/* Tasks */}
      <section className="space-y-3 rounded-[var(--rpb-radius-md)] border border-[var(--rpb-border-strong)] bg-[var(--rpb-surface)] p-4">
        <h2 className="flex items-center gap-2 text-sm font-semibold">
          <CheckSquare className="h-4 w-4 text-[var(--rpb-safe)]" />
          Tasks (workspace.db)
        </h2>
        <form onSubmit={(e) => void addTask(e)} className="flex gap-2">
          <input
            type="text"
            value={taskTitle}
            onChange={(e) => setTaskTitle(e.target.value)}
            placeholder="New task..."
            className="flex-1 rounded-[var(--rpb-radius-sm)] border border-[var(--rpb-border-strong)] bg-[var(--rpb-bg)] px-3 py-1.5 text-xs outline-none"
          />
          <button
            type="submit"
            className="rounded-[var(--rpb-radius-sm)] bg-[var(--rpb-accent)] px-3 py-1.5 text-xs font-medium text-white hover:bg-[var(--rpb-accent-hover)]"
          >
            Add
          </button>
        </form>
        <div className="space-y-1.5">
          {tasks.length === 0 ? (
            <p className="text-xs text-[var(--rpb-fg-muted)]">No tasks yet.</p>
          ) : (
            tasks.map((t) => (
              <div
                key={t.id}
                className="flex items-center justify-between gap-2 rounded border border-[var(--rpb-border)] bg-[var(--rpb-bg)] px-3 py-2 text-xs"
              >
                <label className="flex flex-1 cursor-pointer items-center gap-2">
                  <input
                    type="checkbox"
                    checked={t.completed}
                    onChange={() => void toggleTask(t)}
                  />
                  <span
                    className={
                      t.completed
                        ? "text-[var(--rpb-fg-muted)] line-through"
                        : ""
                    }
                  >
                    {t.title}
                  </span>
                </label>
                <button
                  type="button"
                  aria-label={`Delete task ${t.title}`}
                  onClick={() => void deleteTask(t.id)}
                  className="text-[var(--rpb-fg-muted)] hover:text-[var(--rpb-danger)]"
                >
                  <Trash2 className="h-3.5 w-3.5" />
                </button>
              </div>
            ))
          )}
        </div>
      </section>
    </div>
  );
}
