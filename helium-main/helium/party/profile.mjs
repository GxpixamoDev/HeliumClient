// Verify the Minecraft session used to register a Helium friend account.
export async function joinedProfile(player, serverId) {
  if (typeof player !== "string" || !/^\w{1,16}$/.test(player)) throw Error("Invalid Minecraft name");
  const query = new URLSearchParams({username:player, serverId});
  const response = await fetch("https://sessionserver.mojang.com/session/minecraft/hasJoined?" + query, {
    signal: AbortSignal.timeout(6500), redirect: "error",
  });
  if (!response.ok || response.status === 204) throw Error("Minecraft account lookup failed");
  const {id, name} = await response.json();
  if (typeof id !== "string" || !/^[0-9a-f]{32}$/.test(id) || typeof name !== "string" || name.toLowerCase() !== player.toLowerCase()) {
    throw Error("Profile mismatch");
  }
  return {uuid:id, name};
}
