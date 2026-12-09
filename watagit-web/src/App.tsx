import { useEffect, useState } from 'react';
import { useParams, Link } from 'react-router-dom';
import { FileText, GitCommit, Clock, User, ArrowLeft } from 'lucide-react';

interface RepoData {
  info: {
    name: string;
    branch: string;
    time: number;
  };
  tree: Array<{ path: string }>;
  commits: Array<{
    hash: string;
    [key: string]: unknown;
  }>;
}

function RepoView() {
  const { name } = useParams();
  const [data, setData] = useState<RepoData | null>(null);
  const [error, setError] = useState<string>('');

  useEffect(() => {
    fetch(`http://localhost:8000/${name}.json`) 
      .then(res => res.json())
      .then(setData)
      .catch(e => setError(e.message));
  }, [name]);

  if (error) return <div className="p-8 text-red-500">Error: {error}</div>;
  if (!data) return <div className="p-8 text-gray-500">Loading...</div>;

  return (
    <div className="min-h-screen bg-white text-gray-900 font-sans p-6 max-w-5xl mx-auto">
      
      {/* Header with Back Link */}
      <header className="border-b pb-4 mb-6 flex items-center justify-between">
        <div className="flex items-center gap-4">
          <Link to="/" className="text-sm text-blue-600 hover:underline">← All Repos</Link>
          <h1 className="text-xl font-bold">{data.info.name}</h1>
        </div>
        <span className="text-sm text-gray-500 bg-gray-100 px-2 py-1 rounded">
          {data.info.branch} • {new Date(data.info.time * 1000).toLocaleDateString()}
        </span>
      </header>

      <div className="grid grid-cols-1 md:grid-cols-3 gap-6">
        
        {/* Left: Files Sidebar */}
        <aside className="md:col-span-1 border-r pr-4">
          <h2 className="font-semibold mb-3 flex items-center gap-2">
            <FileText size={16} /> Files
          </h2>
          <ul className="space-y-1 text-sm">
            {data.tree.map(f => (
              <li key={f.path}>
                {/* Navigate to blob viewer */}
                <Link 
                  to={`/repo/${name}/blob/${encodeURIComponent(f.path)}`} 
                  className="block truncate hover:bg-gray-50 p-1 rounded text-blue-700 hover:text-blue-900"
                >
                  {f.path}
                </Link>
              </li>
            ))}
          </ul>
        </aside>

        {/* Right: History (Same as before) */}
        <main className="md:col-span-2 space-y-4">
           <h2 className="font-semibold mb-3 flex items-center gap-2">
            <GitCommit size={16} /> Recent Commits
          </h2>
          {data.commits.map(c => (
            <article key={c.hash} className="border rounded p-4 hover:border-blue-300 transition-colors">
               {/* ... inner commit details ... */}
            </article>
          ))}
        </main>
      </div>
    </div>
  );
}
export default RepoView;